//! Browser extension bridge.
//!
//! ```text
//! extension ──Native Messaging──► OpenPassword.exe (host mode, no window)
//!                                   │  127.0.0.1, random port + 256-bit token
//!                                   ▼  (both in a file only this user can read)
//!                                 running app (this module)
//! ```
//!
//! * Chrome only lets the extension ids listed in the host manifest start the host,
//!   so websites can't reach it (unlike a localhost HTTP/WebSocket server).
//! * On top of the transport, every message is **end-to-end encrypted** with a key
//!   agreed at pairing (X25519 → HKDF → AES-256-GCM, timestamps + nonce replay check).
//!   Pairing needs the vault unlocked and the user's approval in the app after
//!   comparing a 6-digit code shown on both sides. Pairings live in the vault's
//!   encrypted cache (dropped on key rotation) and can be revoked.
//! * The extension can only list the logins that match the page's site
//!   (`op_core::autofill`), fetch one of them to fill it, save a login and generate a
//!   password. There is no "list everything" or export command. Credential requests are
//!   rate-limited.

use std::collections::{HashMap, VecDeque};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use data_encoding::{BASE64, HEXLOWER};
use op_core::autofill;
use op_core::generator::{self, GeneratorOptions};
use op_core::model::{Category, ItemData};
use op_core::totp::Totp;
use op_core::webauthn;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Emitter, State};
use uuid::Uuid;
use zeroize::Zeroizing;

use crate::{AppState, CmdResult, VaultState, err, visible_vaults};

pub(crate) const HOST_NAME: &str = "com.cloudbird.openpassword";
/// Extension ids allowed to start the native host (unpacked build; store ids get added here).
/// Extension ids allowed to use the native-messaging host: the unpacked copy installed
/// with the app (fixed by the manifest "key") and the Chrome Web Store item.
pub(crate) const EXTENSION_IDS: &[&str] = &["bekndldolhppfhfameahedbnpcooaiaj", "gdfhhgijdnbjbjgjjidbamhiehiedhnj"];
pub(crate) const ENDPOINT_FILE: &str = "browser-endpoint.json";
const HOST_MANIFEST: &str = "browser-host.json";
const CACHE: &str = "browser-pairings";
const MAX_FRAME: usize = 1024 * 1024;
const MAX_SKEW_MS: i64 = 120_000;
const PAIR_TIMEOUT: Duration = Duration::from_secs(120);
const FILLS_PER_MINUTE: usize = 60;
const MAX_PAIRINGS: usize = 20;

#[derive(Serialize, Deserialize)]
pub(crate) struct Endpoint {
    pub(crate) port: u16,
    pub(crate) token: String,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct Pairing {
    id: String,
    name: String,
    #[serde(with = "b64")]
    key: Vec<u8>,
    created_at: i64,
    #[serde(default)]
    last_used: i64,
}

impl Drop for Pairing {
    fn drop(&mut self) {
        zeroize::Zeroize::zeroize(&mut self.key);
    }
}

mod b64 {
    use serde::{Deserialize, Deserializer, Serializer};
    pub fn serialize<S: Serializer>(v: &[u8], s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&data_encoding::BASE64.encode(v))
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<u8>, D::Error> {
        let s = String::deserialize(d)?;
        data_encoding::BASE64.decode(s.as_bytes()).map_err(serde::de::Error::custom)
    }
}

/// (received at ms, nonce)
type SeenNonce = (i64, [u8; 12]);

/// Shared state of the bridge (outside the vault mutex).
#[derive(Default)]
pub(crate) struct Browser {
    enabled: AtomicBool,
    listening: AtomicBool,
    token: Mutex<String>,
    /// Pairing requests waiting for the user's answer.
    pending: Mutex<HashMap<String, mpsc::Sender<bool>>>,
    /// Recently seen nonces per pairing (replay protection).
    nonces: Mutex<HashMap<String, VecDeque<SeenNonce>>>,
    /// Credential requests in the last minute per pairing.
    fills: Mutex<HashMap<String, VecDeque<Instant>>>,
}

fn now_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
}

fn random<const N: usize>() -> [u8; N] {
    let mut b = [0u8; N];
    getrandom::fill(&mut b).expect("OS random generator");
    b
}

// ------------------------------------------------------------------ framing

pub(crate) fn read_frame(r: &mut impl Read) -> std::io::Result<Vec<u8>> {
    let mut len = [0u8; 4];
    r.read_exact(&mut len)?;
    let len = u32::from_le_bytes(len) as usize;
    if len > MAX_FRAME {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "frame too large"));
    }
    let mut buf = vec![0u8; len];
    r.read_exact(&mut buf)?;
    Ok(buf)
}

pub(crate) fn write_frame(w: &mut impl Write, data: &[u8]) -> std::io::Result<()> {
    w.write_all(&(data.len() as u32).to_le_bytes())?;
    w.write_all(data)?;
    w.flush()
}

// ------------------------------------------------------------------ crypto

fn aad(pairing: &str, dir: &str) -> Vec<u8> {
    format!("op-browser/v1|{dir}|{pairing}").into_bytes()
}

fn seal(key: &[u8], pairing: &str, plain: &[u8]) -> Option<Value> {
    let nonce: [u8; 12] = random();
    let c = Aes256Gcm::new_from_slice(key).ok()?;
    let ct = c.encrypt(&Nonce::try_from(&nonce[..]).ok()?, Payload { msg: plain, aad: &aad(pairing, "a2e") }).ok()?;
    Some(json!({ "type": "msg", "pairing": pairing, "nonce": BASE64.encode(&nonce), "ct": BASE64.encode(&ct) }))
}

fn open(key: &[u8], pairing: &str, nonce: &[u8], ct: &[u8]) -> Option<Zeroizing<Vec<u8>>> {
    let c = Aes256Gcm::new_from_slice(key).ok()?;
    c.decrypt(&Nonce::try_from(nonce).ok()?, Payload { msg: ct, aad: &aad(pairing, "e2a") }).ok().map(Zeroizing::new)
}

/// Pairing key and the 6-digit code both sides display.
pub(crate) fn pairing_secrets(shared: &[u8; 32], ext_pub: &[u8; 32], app_pub: &[u8; 32]) -> (Zeroizing<[u8; 32]>, String) {
    let salt = [&ext_pub[..], &app_pub[..]].concat();
    let hk = hkdf::Hkdf::<Sha256>::new(Some(&salt), shared);
    let mut key = Zeroizing::new([0u8; 32]);
    hk.expand(b"openpassword/v1/browser", &mut *key).expect("hkdf length");
    let digest = Sha256::digest([b"op-browser-code".as_slice(), ext_pub, app_pub].concat());
    let n = u32::from_be_bytes([digest[0], digest[1], digest[2], digest[3]]) % 1_000_000;
    (key, format!("{:03}-{:03}", n / 1000, n % 1000))
}

// ------------------------------------------------------------------ pairings in the vault

fn load_pairings(state: &AppState) -> Result<Vec<Pairing>, &'static str> {
    let g = state.lock();
    let VaultState::Unlocked(s) = &g.state else { return Err("locked") };
    Ok(s.cache_blob(CACHE).ok().flatten().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default())
}

fn save_pairings(state: &AppState, list: &[Pairing]) -> Result<(), &'static str> {
    let g = state.lock();
    let VaultState::Unlocked(s) = &g.state else { return Err("locked") };
    let json = Zeroizing::new(serde_json::to_vec(list).map_err(|_| "internal")?);
    s.set_cache_blob(CACHE, &json).map_err(|_| "internal")
}

// ------------------------------------------------------------------ server

/// Starts the listener (once) and publishes the endpoint file.
pub(crate) fn start(app: &AppHandle, state: &AppState) {
    let b = state.browser.clone();
    b.enabled.store(true, Ordering::SeqCst);
    let dir = state.data_dir.clone();
    if b.listening.swap(true, Ordering::SeqCst) {
        let _ = write_endpoint(&dir, state);
        return;
    }
    let listener = match TcpListener::bind(("127.0.0.1", 0)) {
        Ok(l) => l,
        Err(_) => {
            b.listening.store(false, Ordering::SeqCst);
            return;
        }
    };
    *b.token.lock().unwrap() = HEXLOWER.encode(&random::<32>());
    let port = listener.local_addr().map(|a| a.port()).unwrap_or(0);
    *PORT.lock().unwrap() = port;
    let _ = write_endpoint(&dir, state);
    let (app, state) = (app.clone(), state.clone());
    std::thread::spawn(move || {
        for conn in listener.incoming().flatten() {
            if !state.browser.enabled.load(Ordering::SeqCst) || !conn.peer_addr().is_ok_and(|a| a.ip().is_loopback()) {
                continue;
            }
            let (app, state) = (app.clone(), state.clone());
            std::thread::spawn(move || {
                let _ = serve(conn, &app, &state);
            });
        }
    });
}

static PORT: Mutex<u16> = Mutex::new(0);

fn write_endpoint(dir: &Path, state: &AppState) -> std::io::Result<()> {
    let ep = Endpoint { port: *PORT.lock().unwrap(), token: state.browser.token.lock().unwrap().clone() };
    let tmp = dir.join(format!("{ENDPOINT_FILE}.tmp"));
    std::fs::write(&tmp, serde_json::to_vec(&ep)?)?;
    std::fs::rename(tmp, dir.join(ENDPOINT_FILE))
}

pub(crate) fn stop(state: &AppState) {
    state.browser.enabled.store(false, Ordering::SeqCst);
    let _ = std::fs::remove_file(state.data_dir.join(ENDPOINT_FILE));
}

fn serve(mut conn: TcpStream, app: &AppHandle, state: &AppState) -> std::io::Result<()> {
    conn.set_nodelay(true)?;
    // First frame: the token from the endpoint file.
    conn.set_read_timeout(Some(Duration::from_secs(5)))?;
    let auth: Value = serde_json::from_slice(&read_frame(&mut conn)?).unwrap_or(Value::Null);
    let expected = state.browser.token.lock().unwrap().clone();
    let given = auth.get("token").and_then(Value::as_str).unwrap_or("");
    if expected.is_empty() || !op_core::crypto::ct_eq(given.as_bytes(), expected.as_bytes()) {
        return Ok(());
    }
    conn.set_read_timeout(None)?;
    let writer = Arc::new(Mutex::new(conn.try_clone()?));
    loop {
        let frame = read_frame(&mut conn)?;
        if !state.browser.enabled.load(Ordering::SeqCst) {
            return Ok(());
        }
        let Ok(msg) = serde_json::from_slice::<Value>(&frame) else { continue };
        let send = |v: Value| -> std::io::Result<()> { write_frame(&mut *writer.lock().unwrap(), v.to_string().as_bytes()) };
        match msg.get("type").and_then(Value::as_str).unwrap_or("") {
            "hello" => send(json!({ "type": "hello", "app": "OpenPassword", "version": env!("CARGO_PKG_VERSION"), "state": vault_state(state) }))?,
            "launch" => {
                crate::show_main_window(app);
                send(json!({ "type": "launched" }))?;
            }
            "pair" => {
                // Runs in its own thread: it waits for the user's answer.
                let (app, state, writer) = (app.clone(), state.clone(), writer.clone());
                std::thread::spawn(move || {
                    let emit = |v: Value| {
                        let _ = write_frame(&mut *writer.lock().unwrap(), v.to_string().as_bytes());
                    };
                    emit(pair(&msg, &app, &state, &emit));
                });
            }
            "msg" => send(handle_msg(&msg, app, state))?,
            _ => send(json!({ "type": "error", "code": "unknown" }))?,
        }
    }
}

fn vault_state(state: &AppState) -> &'static str {
    match state.lock().state {
        VaultState::Unlocked(_) => "unlocked",
        VaultState::Locked(_) | VaultState::Busy => "locked",
        VaultState::Empty => "empty",
    }
}

/// Pairing handshake. `emit` sends intermediate frames (the app's public key, so the
/// extension can show the code while the user decides); the return value is the final frame.
fn pair(msg: &Value, app: &AppHandle, state: &AppState, emit: &dyn Fn(Value)) -> Value {
    let fail = |code: &str| json!({ "type": "pair_denied", "code": code });
    let Some(ext_pub) = msg.get("pub").and_then(Value::as_str).and_then(|s| BASE64.decode(s.as_bytes()).ok()) else { return fail("bad_request") };
    let Ok(ext_pub) = <[u8; 32]>::try_from(ext_pub.as_slice()) else { return fail("bad_request") };
    let name: String = msg.get("name").and_then(Value::as_str).unwrap_or("Navegador").chars().filter(|c| !c.is_control()).take(64).collect();
    let Ok(list) = load_pairings(state) else {
        crate::show_main_window(app);
        return fail("locked");
    };
    if list.len() >= MAX_PAIRINGS {
        return fail("too_many");
    }

    let secret = x25519_dalek::StaticSecret::from(random::<32>());
    let app_pub = x25519_dalek::PublicKey::from(&secret).to_bytes();
    let shared = secret.diffie_hellman(&x25519_dalek::PublicKey::from(ext_pub));
    if !shared.was_contributory() {
        return fail("bad_request");
    }
    let (key, code) = pairing_secrets(shared.as_bytes(), &ext_pub, &app_pub);
    let request_id = Uuid::new_v4().to_string();
    let (tx, rx) = mpsc::channel();
    state.browser.pending.lock().unwrap().insert(request_id.clone(), tx);
    crate::show_main_window(app);
    let _ = app.emit("browser-pair-request", json!({ "requestId": request_id, "name": name, "code": code }));
    emit(json!({ "type": "pair_pending", "pub": BASE64.encode(&app_pub) }));
    let approved = rx.recv_timeout(PAIR_TIMEOUT).unwrap_or(false);
    state.browser.pending.lock().unwrap().remove(&request_id);
    let _ = app.emit("browser-pair-closed", json!({ "requestId": request_id }));
    if !approved {
        return fail("denied");
    }
    let id = Uuid::new_v4().to_string();
    let mut list = match load_pairings(state) {
        Ok(l) => l,
        Err(code) => return fail(code),
    };
    list.push(Pairing { id: id.clone(), name, key: key.to_vec(), created_at: now_ms() / 1000, last_used: 0 });
    if let Err(code) = save_pairings(state, &list) {
        return fail(code);
    }
    json!({ "type": "paired", "pairing": id })
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Request {
    id: u64,
    ts: i64,
    cmd: String,
    #[serde(default)]
    url: String,
    #[serde(default)]
    item: Option<Uuid>,
    #[serde(default)]
    title: String,
    #[serde(default)]
    username: String,
    #[serde(default)]
    password: Zeroizing<String>,
    #[serde(default)]
    field: String,
    /// Passkeys: relying party id, base64url challenge / user handle, allowed ids.
    #[serde(default)]
    rp_id: String,
    #[serde(default)]
    challenge: String,
    #[serde(default)]
    user_handle: String,
    #[serde(default)]
    allow: Vec<String>,
    /// Generator options from the extension (all optional; safe defaults).
    #[serde(default)]
    generator: Option<GenRequest>,
}

#[derive(Deserialize, Clone)]
struct GenRequest {
    #[serde(default)]
    kind: String,
    #[serde(default)]
    length: usize,
    #[serde(default = "yes")]
    digits: bool,
    #[serde(default = "yes")]
    symbols: bool,
}

fn yes() -> bool {
    true
}

/// Clamped generator options: random passwords 8–64 characters, PINs 4–12 digits.
fn generator_options(g: Option<&GenRequest>) -> GeneratorOptions {
    let g = g.cloned().unwrap_or(GenRequest { kind: String::new(), length: 0, digits: true, symbols: true });
    if g.kind == "pin" {
        let length = if g.length == 0 { 6 } else { g.length.clamp(4, 12) };
        return GeneratorOptions { length, lowercase: false, uppercase: false, digits: true, symbols: false, avoid_ambiguous: false };
    }
    let length = if g.length == 0 { 20 } else { g.length.clamp(8, 64) };
    GeneratorOptions { length, lowercase: true, uppercase: true, digits: g.digits, symbols: g.symbols, avoid_ambiguous: true }
}

fn handle_msg(msg: &Value, app: &AppHandle, state: &AppState) -> Value {
    let pid = msg.get("pairing").and_then(Value::as_str).unwrap_or("").to_string();
    let field = |k: &str| msg.get(k).and_then(Value::as_str).and_then(|s| BASE64.decode(s.as_bytes()).ok());
    let (Some(nonce), Some(ct)) = (field("nonce"), field("ct")) else { return json!({ "type": "error", "code": "bad_request" }) };
    let list = match load_pairings(state) {
        Ok(l) => l,
        Err(code) => return json!({ "type": "error", "code": code }),
    };
    let Some(p) = list.iter().find(|p| p.id == pid) else { return json!({ "type": "error", "code": "unpaired" }) };
    let Some(plain) = open(&p.key, &pid, &nonce, &ct) else { return json!({ "type": "error", "code": "bad_message" }) };
    let Ok(req) = serde_json::from_slice::<Request>(&plain) else { return json!({ "type": "error", "code": "bad_request" }) };

    // Freshness + replay.
    let now = now_ms();
    if (now - req.ts).abs() > MAX_SKEW_MS {
        return json!({ "type": "error", "code": "stale" });
    }
    {
        let n: [u8; 12] = nonce.as_slice().try_into().unwrap_or_default();
        let mut all = state.browser.nonces.lock().unwrap();
        let seen = all.entry(pid.clone()).or_default();
        seen.retain(|(t, _)| now - t <= MAX_SKEW_MS * 2);
        if seen.iter().any(|(_, x)| *x == n) {
            return json!({ "type": "error", "code": "replay" });
        }
        seen.push_back((now, n));
    }

    let result = run(&req, &pid, app, state);
    if req.cmd != "status" {
        touch(state, &pid);
    }
    let body = match result {
        Ok(data) => json!({ "id": req.id, "ok": true, "data": data }),
        Err(code) => json!({ "id": req.id, "ok": false, "code": code }),
    };
    let plain = Zeroizing::new(body.to_string());
    seal(&p.key, &pid, plain.as_bytes()).unwrap_or_else(|| json!({ "type": "error", "code": "internal" }))
}

fn touch(state: &AppState, pid: &str) {
    if let Ok(mut list) = load_pairings(state)
        && let Some(p) = list.iter_mut().find(|p| p.id == pid)
        && now_ms() / 1000 - p.last_used > 60
    {
        p.last_used = now_ms() / 1000;
        let _ = save_pairings(state, &list);
    }
}

fn rate_ok(state: &AppState, pid: &str) -> bool {
    let mut all = state.browser.fills.lock().unwrap();
    let q = all.entry(pid.to_string()).or_default();
    q.retain(|t| t.elapsed() < Duration::from_secs(60));
    if q.len() >= FILLS_PER_MINUTE {
        return false;
    }
    q.push_back(Instant::now());
    true
}

fn totp_now(secret: &str) -> Option<Value> {
    let (code, remaining) = Totp::parse(secret).ok()?.now();
    Some(json!({ "code": code, "remaining": remaining }))
}

fn run(req: &Request, pid: &str, app: &AppHandle, state: &AppState) -> Result<Value, &'static str> {
    let check_url = || if autofill::parse_origin(&req.url).is_some() && req.url.starts_with("http") { Ok(()) } else { Err("bad_url") };
    match req.cmd.as_str() {
        "status" => Ok(json!({ "state": vault_state(state) })),
        "open" => {
            crate::show_main_window(app);
            Ok(Value::Null)
        }
        "unpair" => {
            let mut list = load_pairings(state)?;
            list.retain(|p| p.id != pid);
            save_pairings(state, &list)?;
            Ok(Value::Null)
        }
        "generate" => {
            let opts = generator_options(req.generator.as_ref());
            generator::generate_password(&opts).map(|p| json!({ "password": p.as_str() })).map_err(|_| "internal")
        }
        "logins" => {
            check_url()?;
            let g = state.lock();
            let VaultState::Unlocked(s) = &g.state else { return Err("locked") };
            let vaults = visible_vaults(s, &g.settings).map_err(|_| "internal")?;
            let names: HashMap<Uuid, String> = vaults.iter().map(|v| (v.id, v.data.name.clone())).collect();
            let items: Vec<_> = s.list_items(None).map_err(|_| "internal")?.into_iter().filter(|i| names.contains_key(&i.vault_id)).collect();
            let mut list: Vec<Value> = autofill::logins_for(&items, &req.url)
                .into_iter()
                .take(50)
                .map(|(i, q)| json!({
                    "id": i.id, "title": i.data.title, "username": i.data.username.clone().unwrap_or_default(),
                    "vault": names.get(&i.vault_id), "exact": q == 2, "hasTotp": i.data.otp.is_some(),
                }))
                .collect();
            // "Sign in with Google/…" logins: no secret, the extension clicks the site's button.
            list.extend(autofill::social_logins_for(&items, &req.url).into_iter().take(10).map(|(i, q, provider)| json!({
                "id": i.id, "title": i.data.title, "username": i.data.username.clone().unwrap_or_default(),
                "vault": names.get(&i.vault_id), "exact": q == 2, "hasTotp": false, "social": provider,
            })));
            Ok(json!({ "logins": list }))
        }
        "fill" | "totp" | "copy" => {
            check_url()?;
            if !rate_ok(state, pid) {
                return Err("rate_limited");
            }
            let id = req.item.ok_or("bad_request")?;
            let g = state.lock();
            let VaultState::Unlocked(s) = &g.state else { return Err("locked") };
            let visible: Vec<Uuid> = visible_vaults(s, &g.settings).map_err(|_| "internal")?.into_iter().map(|v| v.id).collect();
            let item = s.get_item(id).map_err(|_| "not_found")?;
            if !visible.contains(&item.vault_id) || !autofill::allowed(&item, &req.url) {
                return Err("not_allowed");
            }
            if req.cmd == "copy" {
                // Copied by the app: cleared after the configured delay and kept out of
                // the clipboard history, unlike a copy made by the browser.
                let text = match req.field.as_str() {
                    "username" => item.data.username.clone(),
                    "password" => item.data.password.clone(),
                    "totp" => item.data.otp.as_deref().and_then(|o| Totp::parse(o).ok()).map(|t| t.now().0),
                    _ => return Err("bad_request"),
                }
                .filter(|t| !t.is_empty())
                .ok_or("empty")?;
                let secs = g.settings.clipboard_clear_seconds;
                drop(g);
                crate::clipboard::copy_and_clear(text, secs).map_err(|_| "clipboard")?;
                return Ok(Value::Null);
            }
            let totp = item.data.otp.as_deref().and_then(totp_now);
            if req.cmd == "totp" {
                return totp.ok_or("no_totp");
            }
            Ok(json!({
                "username": item.data.username.clone().unwrap_or_default(),
                "password": item.data.password.clone().unwrap_or_default(),
                "totp": totp,
            }))
        }
        "check" => {
            // After a login form is submitted: is this login new, known, or a changed password?
            check_url()?;
            if !rate_ok(state, pid) {
                return Err("rate_limited");
            }
            let g = state.lock();
            let VaultState::Unlocked(s) = &g.state else { return Err("locked") };
            let visible: Vec<Uuid> = visible_vaults(s, &g.settings).map_err(|_| "internal")?.into_iter().map(|v| v.id).collect();
            let items: Vec<_> = s.list_items(None).map_err(|_| "internal")?.into_iter().filter(|i| visible.contains(&i.vault_id)).collect();
            let user = req.username.trim().to_lowercase();
            let mut changed = None;
            for (i, _) in autofill::logins_for(&items, &req.url) {
                let same_pw = op_core::crypto::ct_eq(i.data.password.as_deref().unwrap_or("").as_bytes(), req.password.as_bytes());
                let same_user = i.data.username.as_deref().unwrap_or("").trim().to_lowercase() == user;
                if same_pw && (same_user || user.is_empty()) {
                    return Ok(json!({ "status": "same" }));
                }
                if same_user && changed.is_none() {
                    changed = Some(json!({ "status": "changed", "item": i.id, "title": i.data.title }));
                }
            }
            Ok(changed.unwrap_or_else(|| json!({ "status": "new" })))
        }
        "save" => {
            check_url()?;
            if !rate_ok(state, pid) {
                return Err("rate_limited");
            }
            let origin = autofill::parse_origin(&req.url).ok_or("bad_url")?;
            if req.password.is_empty() || req.password.len() > 1024 || req.username.len() > 512 || req.title.len() > 200 {
                return Err("bad_request");
            }
            let mut g = state.lock();
            let settings = g.settings.clone();
            let VaultState::Unlocked(s) = &mut g.state else { return Err("locked") };
            let vaults = visible_vaults(s, &settings).map_err(|_| "internal")?;
            let id = if let Some(id) = req.item {
                // Update the password of an existing login for this site.
                let item = s.get_item(id).map_err(|_| "not_found")?;
                if !vaults.iter().any(|v| v.id == item.vault_id) || !autofill::allowed(&item, &req.url) {
                    return Err("not_allowed");
                }
                let mut data = item.data.clone();
                data.password = Some(req.password.to_string());
                if !req.username.is_empty() {
                    data.username = Some(req.username.clone());
                }
                s.update_item(id, data).map_err(|_| "internal")?.id
            } else {
                let vault = vaults.first().ok_or("no_vault")?.id;
                let mut data = ItemData::default();
                data.category = Category::Login;
                data.title = if req.title.trim().is_empty() { autofill::site_of(&origin.host).unwrap_or(&origin.host).to_string() } else { req.title.trim().to_string() };
                data.username = (!req.username.is_empty()).then(|| req.username.clone());
                data.password = Some(req.password.to_string());
                let port = origin.port.map(|p| format!(":{p}")).unwrap_or_default();
                data.urls = vec![format!("{}://{}{}", origin.scheme, origin.host, port)];
                s.create_item(vault, data).map_err(|_| "internal")?.id
            };
            drop(g);
            let _ = app.emit("vault-synced", ());
            Ok(json!({ "id": id }))
        }
        "save_social" => {
            // Records that the user signs in to this site with an identity provider
            // (no password). `field` = provider name from the fixed list.
            check_url()?;
            if !rate_ok(state, pid) {
                return Err("rate_limited");
            }
            let origin = autofill::parse_origin(&req.url).ok_or("bad_url")?;
            let provider = *autofill::PROVIDERS.iter().find(|p| **p == req.field).ok_or("bad_request")?;
            if req.username.len() > 512 {
                return Err("bad_request");
            }
            let mut g = state.lock();
            let settings = g.settings.clone();
            let VaultState::Unlocked(s) = &mut g.state else { return Err("locked") };
            let vaults = visible_vaults(s, &settings).map_err(|_| "internal")?;
            let visible: Vec<Uuid> = vaults.iter().map(|v| v.id).collect();
            let items: Vec<_> = s.list_items(None).map_err(|_| "internal")?.into_iter().filter(|i| visible.contains(&i.vault_id)).collect();
            if let Some((i, _, _)) = autofill::social_logins_for(&items, &req.url).into_iter().find(|(_, _, p)| *p == provider) {
                return Ok(json!({ "id": i.id, "existing": true }));
            }
            let vault = vaults.first().ok_or("no_vault")?.id;
            let mut data = ItemData::default();
            data.category = Category::Login;
            data.title = autofill::site_of(&origin.host).unwrap_or(&origin.host).to_string();
            data.username = (!req.username.trim().is_empty()).then(|| req.username.trim().to_string());
            let port = origin.port.map(|p| format!(":{p}")).unwrap_or_default();
            data.urls = vec![format!("{}://{}{}", origin.scheme, origin.host, port)];
            data.fields.push(autofill::sign_in_with_field(provider));
            let id = s.create_item(vault, data).map_err(|_| "internal")?.id;
            drop(g);
            let _ = app.emit("vault-synced", ());
            Ok(json!({ "id": id, "existing": false }))
        }
        "passkeys" => {
            // Passkeys usable on this page (for the sign-in prompt). No secret leaves.
            check_url()?;
            let g = state.lock();
            let VaultState::Unlocked(s) = &g.state else { return Err("locked") };
            let list: Vec<Value> = passkey_items(s, &g.settings, &req.url, &req.rp_id, &req.allow)?
                .into_iter()
                .map(|i| {
                    let pk = i.data.passkey.as_ref();
                    json!({
                        "id": i.id, "title": i.data.title,
                        "username": pk.and_then(|p| p.user_name.clone()).or_else(|| i.data.username.clone()).unwrap_or_default(),
                    })
                })
                .collect();
            Ok(json!({ "passkeys": list }))
        }
        "passkey_get" => {
            check_url()?;
            if !rate_ok(state, pid) {
                return Err("rate_limited");
            }
            let id = req.item.ok_or("bad_request")?;
            let g = state.lock();
            let VaultState::Unlocked(s) = &g.state else { return Err("locked") };
            let item = passkey_items(s, &g.settings, &req.url, &req.rp_id, &req.allow)?.into_iter().find(|i| i.id == id).ok_or("not_allowed")?;
            let pk = item.data.passkey.as_ref().ok_or("not_allowed")?;
            let a = webauthn::assert(pk, &page_origin(&req.url)?, &req.challenge).map_err(|_| "passkey_failed")?;
            serde_json::to_value(a).map_err(|_| "internal")
        }
        "passkey_create" => {
            check_url()?;
            if !rate_ok(state, pid) {
                return Err("rate_limited");
            }
            if req.username.len() > 512 || req.title.len() > 200 || req.user_handle.len() > 128 {
                return Err("bad_request");
            }
            let origin = page_origin(&req.url)?;
            let (passkey, att) = webauthn::create(&origin, &req.rp_id, &req.user_handle, &req.username, &req.challenge)
                .map_err(|_| "passkey_failed")?;
            let mut g = state.lock();
            let settings = g.settings.clone();
            let VaultState::Unlocked(s) = &mut g.state else { return Err("locked") };
            let vaults = visible_vaults(s, &settings).map_err(|_| "internal")?;
            let ids: Vec<Uuid> = vaults.iter().map(|v| v.id).collect();
            let items: Vec<_> = s.list_items(None).map_err(|_| "internal")?.into_iter().filter(|i| ids.contains(&i.vault_id)).collect();
            let user = req.username.trim().to_lowercase();
            // Attach it to the login of this site and account, if there is one without a passkey.
            let existing = autofill::logins_for(&items, &req.url).into_iter().map(|(i, _)| i).find(|i| {
                i.data.passkey.is_none() && !user.is_empty() && i.data.username.as_deref().unwrap_or("").trim().to_lowercase() == user
            });
            let id = match existing {
                Some(i) => {
                    let id = i.id;
                    s.merge_into_item(id, &[], Some(passkey)).map_err(|_| "internal")?;
                    id
                }
                None => {
                    let vault = vaults.first().ok_or("no_vault")?.id;
                    let mut data = ItemData::default();
                    data.category = Category::Login;
                    data.title = if req.title.trim().is_empty() { autofill::site_of(&req.rp_id).unwrap_or(&req.rp_id).to_string() } else { req.title.trim().to_string() };
                    data.username = (!req.username.is_empty()).then(|| req.username.clone());
                    data.urls = vec![format!("https://{}", req.rp_id.trim().to_ascii_lowercase())];
                    data.passkey = Some(passkey);
                    s.create_item(vault, data).map_err(|_| "internal")?.id
                }
            };
            drop(g);
            let _ = app.emit("vault-synced", ());
            let mut v = serde_json::to_value(att).map_err(|_| "internal")?;
            v["item"] = json!(id);
            Ok(v)
        }
        _ => Err("unknown"),
    }
}

/// `scheme://host[:port]` of the page (as reported by the browser, not the page).
fn page_origin(url: &str) -> Result<String, &'static str> {
    let o = autofill::parse_origin(url).ok_or("bad_url")?;
    Ok(format!("{}://{}{}", o.scheme, o.host, o.port.map(|p| format!(":{p}")).unwrap_or_default()))
}

/// Items with a passkey that this page may use: the relying party must belong to the
/// page's origin, match the requested `rp_id` and, if the site listed credentials,
/// be one of them.
fn passkey_items(s: &op_core::Session, settings: &crate::settings::Settings, url: &str, rp_id: &str, allow: &[String]) -> Result<Vec<op_core::model::Item>, &'static str> {
    let origin = page_origin(url)?;
    let rp = if rp_id.trim().is_empty() { autofill::parse_origin(url).ok_or("bad_url")?.host } else { rp_id.trim().to_ascii_lowercase() };
    if !webauthn::rp_id_allowed(&origin, &rp) {
        return Err("not_allowed");
    }
    let canon = |id: &str| webauthn::b64_any(id).ok();
    let allowed: Vec<Vec<u8>> = allow.iter().filter_map(|a| canon(a)).collect();
    let vaults: Vec<Uuid> = visible_vaults(s, settings).map_err(|_| "internal")?.into_iter().map(|v| v.id).collect();
    Ok(s.list_items(None)
        .map_err(|_| "internal")?
        .into_iter()
        .filter(|i| vaults.contains(&i.vault_id) && !i.data.archived)
        .filter(|i| {
            i.data.passkey.as_ref().is_some_and(|p| {
                p.rp_id.eq_ignore_ascii_case(&rp)
                    && webauthn::rp_id_allowed(&origin, &p.rp_id)
                    && (allowed.is_empty() || canon(&p.credential_id).is_some_and(|c| allowed.contains(&c)))
            })
        })
        .take(50)
        .collect())
}

// ------------------------------------------------------------------ host registration

fn host_manifest(exe: &Path) -> Value {
    json!({
        "name": HOST_NAME,
        "description": "OpenPassword browser integration",
        "path": exe,
        "type": "stdio",
        "allowed_origins": EXTENSION_IDS.iter().map(|id| format!("chrome-extension://{id}/")).collect::<Vec<_>>(),
    })
}

/// Registry keys read by Chrome, Edge, Brave (uses Chrome's) and Chromium.
#[cfg(windows)]
const REG_PATHS: &[&str] = &[
    "Software\\Google\\Chrome\\NativeMessagingHosts\\com.cloudbird.openpassword",
    "Software\\Microsoft\\Edge\\NativeMessagingHosts\\com.cloudbird.openpassword",
    "Software\\Chromium\\NativeMessagingHosts\\com.cloudbird.openpassword",
];

#[cfg(windows)]
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub(crate) fn register(dir: &Path) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let manifest = dir.join(HOST_MANIFEST);
    std::fs::write(&manifest, serde_json::to_vec_pretty(&host_manifest(&exe)).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::Registry::{HKEY, HKEY_CURRENT_USER, KEY_SET_VALUE, REG_OPTION_NON_VOLATILE, REG_SZ, RegCloseKey, RegCreateKeyExW, RegSetValueExW};
        let value = wide(&manifest.to_string_lossy());
        for path in REG_PATHS {
            let mut key: HKEY = std::ptr::null_mut();
            // SAFETY: valid null-terminated UTF-16 strings and out-pointer; the key is closed below.
            let rc = unsafe {
                RegCreateKeyExW(HKEY_CURRENT_USER, wide(path).as_ptr(), 0, std::ptr::null(), REG_OPTION_NON_VOLATILE, KEY_SET_VALUE, std::ptr::null(), &mut key, std::ptr::null_mut())
            };
            if rc != 0 {
                return Err(format!("registry error {rc}"));
            }
            // SAFETY: `value` outlives the call; size in bytes includes the terminator.
            let rc = unsafe { RegSetValueExW(key, std::ptr::null(), 0, REG_SZ, value.as_ptr().cast(), (value.len() * 2) as u32) };
            // SAFETY: `key` was opened above.
            unsafe { RegCloseKey(key) };
            if rc != 0 {
                return Err(format!("registry error {rc}"));
            }
        }
    }
    Ok(())
}

pub(crate) fn unregister(dir: &Path) {
    let _ = std::fs::remove_file(dir.join(HOST_MANIFEST));
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, RegDeleteKeyW};
        for path in REG_PATHS {
            // SAFETY: valid null-terminated UTF-16 string.
            unsafe { RegDeleteKeyW(HKEY_CURRENT_USER, wide(path).as_ptr()) };
        }
    }
}

/// Applies the setting: register + listen, or stop + unregister.
pub(crate) fn apply(app: &AppHandle, state: &AppState, enabled: bool) {
    if enabled {
        let _ = register(&state.data_dir);
        start(app, state);
    } else {
        stop(state);
        unregister(&state.data_dir);
    }
}

// ------------------------------------------------------------------ commands

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PairingInfo {
    id: String,
    name: String,
    created_at: i64,
    last_used: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BrowserStatus {
    enabled: bool,
    pairings: Vec<PairingInfo>,
    extension_dir: Option<PathBuf>,
}

pub(crate) fn extension_dir(app: &AppHandle) -> Option<PathBuf> {
    use tauri::Manager;
    let bundled = app.path().resource_dir().ok().map(|d| d.join("extension"));
    let dev = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../extension");
    let dir = bundled.filter(|d| d.join("manifest.json").exists()).or_else(|| dev.join("manifest.json").exists().then(|| dev.canonicalize().unwrap_or(dev)))?;
    // Chrome's "Load unpacked" picker does not accept verbatim (\\?\) paths.
    let s = dir.to_string_lossy();
    Some(s.strip_prefix(r"\\?\").map(PathBuf::from).unwrap_or_else(|| dir.clone()))
}

#[tauri::command]
pub(crate) fn browser_status(app: AppHandle, state: State<'_, AppState>) -> CmdResult<BrowserStatus> {
    let list = load_pairings(&state).map_err(|c| err(c, c))?;
    Ok(BrowserStatus {
        enabled: state.browser.enabled.load(Ordering::SeqCst),
        pairings: list.iter().map(|p| PairingInfo { id: p.id.clone(), name: p.name.clone(), created_at: p.created_at, last_used: p.last_used }).collect(),
        extension_dir: extension_dir(&app),
    })
}

#[tauri::command]
pub(crate) fn browser_pair_respond(state: State<'_, AppState>, request_id: String, approve: bool) {
    if let Some(tx) = state.browser.pending.lock().unwrap().remove(&request_id) {
        let _ = tx.send(approve);
    }
}

#[tauri::command]
pub(crate) fn browser_revoke(state: State<'_, AppState>, id: String) -> CmdResult<()> {
    let mut list = load_pairings(&state).map_err(|c| err(c, c))?;
    list.retain(|p| p.id != id);
    save_pairings(&state, &list).map_err(|c| err(c, c))
}

#[tauri::command]
pub(crate) fn browser_open_extension_dir(app: AppHandle) -> CmdResult<()> {
    let dir = extension_dir(&app).ok_or_else(|| err("not_found", "extension folder not found"))?;
    #[cfg(windows)]
    std::process::Command::new("explorer.exe").arg(dir).spawn().map_err(|e| err("internal", e.to_string()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generator_options_are_clamped() {
        let g = |v: Value| generator_options(serde_json::from_value::<GenRequest>(v).ok().as_ref());
        let d = generator_options(None);
        assert_eq!((d.length, d.digits, d.symbols, d.lowercase), (20, true, true, true));
        let pin = g(json!({ "kind": "pin", "length": 99 }));
        assert_eq!((pin.length, pin.lowercase, pin.uppercase, pin.symbols, pin.digits), (12, false, false, false, true));
        assert_eq!(g(json!({ "kind": "pin" })).length, 6);
        let r = g(json!({ "kind": "random", "length": 2, "symbols": false }));
        assert_eq!((r.length, r.symbols, r.digits), (8, false, true));
        assert_eq!(g(json!({ "length": 500 })).length, 64);
    }

    #[test]
    fn pairing_code_and_key_agree() {
        let a = x25519_dalek::StaticSecret::from([7u8; 32]);
        let b = x25519_dalek::StaticSecret::from([9u8; 32]);
        let (pa, pb) = (x25519_dalek::PublicKey::from(&a).to_bytes(), x25519_dalek::PublicKey::from(&b).to_bytes());
        let s1 = a.diffie_hellman(&x25519_dalek::PublicKey::from(pb));
        let s2 = b.diffie_hellman(&x25519_dalek::PublicKey::from(pa));
        let (k1, c1) = pairing_secrets(s1.as_bytes(), &pa, &pb);
        let (k2, c2) = pairing_secrets(s2.as_bytes(), &pa, &pb);
        assert_eq!(*k1, *k2);
        assert_eq!(c1, c2);
        assert_eq!(c1.len(), 7);
        // Vector produced by the extension's WebCrypto code (bridge.js `derive` + request
        // encryption) with the same private keys: proves both sides interoperate.
        assert_eq!(c1, "898-950");
        let ct = data_encoding::HEXLOWER.decode(b"be4496276ffdc1c968f0685afded97d2e6162ffd3ab5441b").unwrap();
        assert_eq!(&open(&k1[..], "pair-1", &[3u8; 12], &ct).unwrap()[..], br#"{"id":1}"#);
    }

    #[test]
    fn messages_are_bound_to_direction_and_pairing() {
        let key = [3u8; 32];
        let v = seal(&key, "p1", b"{}").unwrap();
        let nonce = BASE64.decode(v["nonce"].as_str().unwrap().as_bytes()).unwrap();
        let ct = BASE64.decode(v["ct"].as_str().unwrap().as_bytes()).unwrap();
        // An app→extension message can't be replayed as extension→app, nor for another pairing.
        assert!(open(&key, "p1", &nonce, &ct).is_none());
        let c = Aes256Gcm::new_from_slice(&key).unwrap();
        let ct2 = c.encrypt(&Nonce::try_from(&nonce[..]).unwrap(), Payload { msg: b"hi", aad: &aad("p1", "e2a") }).unwrap();
        assert_eq!(&open(&key, "p1", &nonce, &ct2).unwrap()[..], b"hi");
        assert!(open(&key, "p2", &nonce, &ct2).is_none());
    }

    #[test]
    fn frames_are_bounded() {
        let mut buf = Vec::new();
        write_frame(&mut buf, b"hello").unwrap();
        assert_eq!(read_frame(&mut buf.as_slice()).unwrap(), b"hello");
        let big = ((MAX_FRAME + 1) as u32).to_le_bytes();
        assert!(read_frame(&mut big.as_slice()).is_err());
    }
}
