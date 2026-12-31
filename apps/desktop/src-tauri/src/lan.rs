//! Sync between the user's own devices on the local network: no server, no cloud.
//!
//! * **Discovery**: mDNS (`_openpassword._tcp.local.`). The advertisement only holds a
//!   random device id, the computer name and a *discovery tag* derived from the
//!   Account Key, so devices of the same account recognise each other while anyone
//!   else on the network only sees an opaque value.
//! * **Channel**: TCP + Noise `NNpsk0` (X25519, ChaCha20-Poly1305, BLAKE2s) keyed with
//!   a sub-key of the Account Key: only devices that unlocked the same account can
//!   complete the handshake; traffic is encrypted with forward secrecy.
//! * **Payload**: the ciphertext rows of `op_core::sync`, each one authenticated again,
//!   so even a compromised channel could not inject or roll back data.
//! * **Pairing** a new device: the existing device shows a one-time 9-digit code
//!   (valid 5 minutes, one attempt). Both sides run SPAKE2 on it, so the code can't be
//!   brute-forced offline from captured traffic. The new device receives only the
//!   account header (Account Key still wrapped by the master password + Secret Key)
//!   and must then be unlocked with both, exactly like a restored backup.
//!
//! Sync only runs while the vault is unlocked; locking stops all networking.

use std::collections::BTreeMap;
use std::io::{ErrorKind, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use mdns_sd::{ServiceDaemon, ServiceEvent, ServiceInfo};
use op_core::crypto::{self, Key};
use op_core::sync::{AccountHeader, DigestEntry, SyncRecord};
use serde::{Deserialize, Serialize};
use snow::{Builder, TransportState};
use spake2::{Ed25519Group, Identity, Password, Spake2};
use tauri::{AppHandle, Emitter};

/// Where protocol events go (the window in the app, a recorder in tests).
pub(crate) trait Notify: Send + Sync {
    fn event(&self, name: &str, payload: serde_json::Value);
}

impl Notify for AppHandle {
    fn event(&self, name: &str, payload: serde_json::Value) {
        let _ = self.emit(name, payload);
    }
}
use uuid::Uuid;
use zeroize::Zeroizing;

use crate::{AppState, VaultState};

const SERVICE: &str = "_openpassword._tcp.local.";
const NOISE: &str = "Noise_NNpsk0_25519_ChaChaPoly_BLAKE2s";
const MODE_SYNC: u8 = 1;
const MODE_PAIR: u8 = 2;
const MAX_MSG: usize = 64 << 20;
const CHUNK: usize = 65535 - 16;
const PAIRING_TTL: Duration = Duration::from_secs(300);
const PERIODIC: Duration = Duration::from_secs(30);

/// LAN sync state, kept inside the app state (same mutex as the session).
#[derive(Default)]
pub(crate) struct Lan {
    running: Option<Running>,
    pairing: Option<Pairing>,
    peers: BTreeMap<Uuid, Peer>,
    last_sync: Option<i64>,
    /// New device: account header received through pairing, waiting for the
    /// master password + Secret Key.
    pub(crate) joining: Option<PairOffer>,
}

struct Running {
    ctx: Arc<Ctx>,
    daemon: ServiceDaemon,
    port: u16,
}

struct Ctx {
    key: Zeroizing<[u8; 32]>,
    tag: String,
    device_id: Uuid,
    name: String,
    stop: AtomicBool,
    /// Set to request a sync round as soon as possible.
    wake: AtomicBool,
}

struct Pairing {
    code: Zeroizing<String>,
    expires: Instant,
}

#[derive(Clone)]
struct Peer {
    name: String,
    addrs: Vec<SocketAddr>,
    last_sync: Option<i64>,
    last_error: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LanStatus {
    running: bool,
    device_name: String,
    last_sync: Option<i64>,
    peers: Vec<PeerStatus>,
    pairing_code: Option<String>,
    pairing_expires_in: Option<u64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PeerStatus {
    name: String,
    last_sync: Option<i64>,
    error: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct Hello {
    device_id: Uuid,
    name: String,
    digest: Vec<DigestEntry>,
}

/// What the existing device sends to a (re-)joining one: the account header and
/// every encrypted row, so the new replica is complete before anything is merged
/// into it. Nothing here is readable without the master password + Secret Key.
#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct PairOffer {
    pub(crate) header: AccountHeader,
    pub(crate) name: String,
    #[serde(default)]
    pub(crate) records: Vec<SyncRecord>,
}

pub(crate) fn device_name() -> String {
    let n = std::env::var("COMPUTERNAME").or_else(|_| std::env::var("HOSTNAME")).unwrap_or_else(|_| "OpenPassword".into());
    n.chars().filter(|c| c.is_alphanumeric() || *c == '-' || *c == ' ').take(40).collect()
}

fn discovery_tag(key: &[u8; 32]) -> String {
    let sub = crypto::derive_subkey(&Key::from_bytes(*key), "op/v1/lan-discovery").expect("hkdf");
    data_encoding::HEXLOWER.encode(&sub.as_bytes()[..10])
}

impl Lan {
    pub(crate) fn is_running(&self) -> bool {
        self.running.is_some()
    }

    /// Stops all networking and forgets the keys (called on lock).
    pub(crate) fn stop(&mut self) {
        if let Some(r) = self.running.take() {
            r.ctx.stop.store(true, Ordering::SeqCst);
            let _ = r.daemon.shutdown();
        }
        self.pairing = None;
        self.peers.clear();
    }

    fn advertise(&self) {
        let Some(r) = &self.running else { return };
        let pairing = if self.pairing.as_ref().is_some_and(|p| p.expires > Instant::now()) { "1" } else { "0" };
        let instance = format!("op-{}", &r.ctx.device_id.simple().to_string()[..12]);
        let host = format!("{instance}.local.");
        let props = [("t", r.ctx.tag.as_str()), ("d", &r.ctx.device_id.to_string()), ("n", r.ctx.name.as_str()), ("p", pairing)];
        if let Ok(info) = ServiceInfo::new(SERVICE, &instance, &host, "", r.port, &props[..]) {
            let _ = r.daemon.register(info.enable_addr_auto());
        }
    }
}

/// Starts LAN sync if the vault is unlocked and it is not running yet.
pub(crate) fn start(app: &AppHandle, st: &AppState) {
    let mut g = st.lock();
    if g.lan.running.is_some() {
        return;
    }
    let VaultState::Unlocked(s) = &g.state else { return };
    let (Ok(key), Ok(device_id)) = (s.sync_transport_key(), s.device_id()) else { return };
    let key = Zeroizing::new(*key.as_bytes());
    let ctx = Arc::new(Ctx {
        tag: discovery_tag(&key),
        key,
        device_id,
        name: device_name(),
        stop: AtomicBool::new(false),
        wake: AtomicBool::new(true),
    });
    let Ok(listener) = TcpListener::bind((Ipv4Addr::UNSPECIFIED, 0)) else { return };
    let _ = listener.set_nonblocking(true);
    let Ok(port) = listener.local_addr().map(|a| a.port()) else { return };
    let Ok(daemon) = ServiceDaemon::new() else { return };
    let browse = daemon.browse(SERVICE).ok();
    g.lan.running = Some(Running { ctx: ctx.clone(), daemon, port });
    g.lan.advertise();
    drop(g);

    // Incoming connections.
    {
        let (ctx, st, app) = (ctx.clone(), st.clone(), app.clone());
        std::thread::spawn(move || {
            while !ctx.stop.load(Ordering::SeqCst) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        let (ctx, st, app) = (ctx.clone(), st.clone(), app.clone());
                        std::thread::spawn(move || {
                            let _ = stream.set_nonblocking(false);
                            let _ = serve(stream, &ctx, &st, &app);
                        });
                    }
                    Err(e) if e.kind() == ErrorKind::WouldBlock => std::thread::sleep(Duration::from_millis(250)),
                    Err(_) => std::thread::sleep(Duration::from_secs(1)),
                }
            }
        });
    }
    // Discovery of the account's other devices.
    if let Some(rx) = browse {
        let (ctx, st) = (ctx.clone(), st.clone());
        std::thread::spawn(move || {
            while !ctx.stop.load(Ordering::SeqCst) {
                let Ok(ev) = rx.recv_timeout(Duration::from_secs(1)) else { continue };
                if let ServiceEvent::ServiceResolved(info) = ev {
                    let tag_ok = info.get_property_val_str("t").is_some_and(|t| crypto::ct_eq(t.as_bytes(), ctx.tag.as_bytes()));
                    let Some(id) = info.get_property_val_str("d").and_then(|d| Uuid::parse_str(d).ok()) else { continue };
                    if !tag_ok || id == ctx.device_id {
                        continue;
                    }
                    let name = info.get_property_val_str("n").unwrap_or("?").to_string();
                    let addrs: Vec<SocketAddr> = info.get_addresses_v4().into_iter().map(|ip| SocketAddr::V4(SocketAddrV4::new(ip, info.get_port()))).collect();
                    let mut g = st.lock();
                    let peer = g.lan.peers.entry(id).or_insert(Peer { name: name.clone(), addrs: Vec::new(), last_sync: None, last_error: None });
                    peer.name = name;
                    peer.addrs = addrs;
                    ctx.wake.store(true, Ordering::SeqCst);
                }
            }
        });
    }
    // Sync rounds: right after start, when a peer appears, after local changes, and
    // every 30 s.
    {
        let (ctx, st, app) = (ctx, st.clone(), app.clone());
        std::thread::spawn(move || {
            let mut last_rev = -1;
            let mut last_round = Instant::now() - PERIODIC;
            while !ctx.stop.load(Ordering::SeqCst) {
                std::thread::sleep(Duration::from_secs(2));
                let rev = crate::with_session_quiet(&st, |s| s.revision()).unwrap_or(last_rev);
                let due = ctx.wake.swap(false, Ordering::SeqCst) || rev != last_rev || last_round.elapsed() >= PERIODIC;
                if !due {
                    continue;
                }
                last_round = Instant::now();
                round(&ctx, &st, &app);
                last_rev = crate::with_session_quiet(&st, |s| s.revision()).unwrap_or(rev);
            }
        });
    }
}

/// Syncs with every known peer once.
fn round(ctx: &Ctx, st: &AppState, app: &dyn Notify) {
    let peers: Vec<(Uuid, Vec<SocketAddr>)> = st.lock().lan.peers.iter().map(|(id, p)| (*id, p.addrs.clone())).collect();
    for (id, addrs) in peers {
        if ctx.stop.load(Ordering::SeqCst) {
            return;
        }
        let res = addrs.iter().find_map(|a| TcpStream::connect_timeout(a, Duration::from_secs(3)).ok()).ok_or_else(|| "unreachable".to_string()).and_then(|s| sync_as_client(s, ctx, st, app));
        let mut g = st.lock();
        let now = op_core::now_unix();
        if let Some(p) = g.lan.peers.get_mut(&id) {
            match res {
                Ok(()) => {
                    p.last_sync = Some(now);
                    p.last_error = None;
                }
                Err(e) => p.last_error = Some(e),
            }
        }
        if g.lan.peers.get(&id).is_some_and(|p| p.last_error.is_none()) {
            g.lan.last_sync = Some(now);
        }
    }
    app.event("lan-status", serde_json::Value::Null);
}

fn sync_as_client(mut s: TcpStream, ctx: &Ctx, st: &AppState, app: &dyn Notify) -> Result<(), String> {
    timeouts(&s);
    s.write_all(&[MODE_SYNC]).map_err(e2s)?;
    let mut t = handshake(&mut s, &ctx.key, sync_prologue(&ctx.tag).as_bytes(), true)?;
    let digest = crate::with_session_quiet(st, |x| x.sync_digest()).map_err(|_| "locked")?;
    send_json(&mut s, &mut t, &Hello { device_id: ctx.device_id, name: ctx.name.clone(), digest })?;
    let theirs: Hello = recv_json(&mut s, &mut t)?;
    let incoming = recv_records(&mut s, &mut t)?;
    let outgoing = crate::with_session_quiet(st, |x| x.sync_changes_for(&theirs.digest)).map_err(|_| "locked")?;
    send_records(&mut s, &mut t, outgoing)?;
    apply(st, app, incoming)?;
    let _: bool = recv_json(&mut s, &mut t)?;
    Ok(())
}

fn serve(mut s: TcpStream, ctx: &Ctx, st: &AppState, app: &dyn Notify) -> Result<(), String> {
    timeouts(&s);
    let mut mode = [0u8];
    s.read_exact(&mut mode).map_err(e2s)?;
    match mode[0] {
        MODE_SYNC => {
            let mut t = handshake(&mut s, &ctx.key, sync_prologue(&ctx.tag).as_bytes(), false)?;
            let hello: Hello = recv_json(&mut s, &mut t)?;
            let (digest, outgoing) = crate::with_session_quiet(st, |x| Ok((x.sync_digest()?, x.sync_changes_for(&hello.digest)?))).map_err(|_| "locked")?;
            send_json(&mut s, &mut t, &Hello { device_id: ctx.device_id, name: ctx.name.clone(), digest })?;
            send_records(&mut s, &mut t, outgoing)?;
            let incoming = recv_records(&mut s, &mut t)?;
            let ok = apply(st, app, incoming).is_ok();
            send_json(&mut s, &mut t, &ok)?;
            let mut g = st.lock();
            let now = op_core::now_unix();
            g.lan.last_sync = Some(now);
            let p = g.lan.peers.entry(hello.device_id).or_insert(Peer { name: hello.name.clone(), addrs: Vec::new(), last_sync: None, last_error: None });
            p.last_sync = Some(now);
            p.last_error = None;
            drop(g);
            app.event("lan-status", serde_json::Value::Null);
            Ok(())
        }
        MODE_PAIR => serve_pairing(s, ctx, st, app),
        _ => Err("bad mode".into()),
    }
}

fn apply(st: &AppState, app: &dyn Notify, records: Vec<SyncRecord>) -> Result<(), String> {
    if records.is_empty() {
        return Ok(());
    }
    let stats = crate::with_session_quiet(st, |x| x.sync_apply(records)).map_err(|_| "rejected".to_string())?;
    if stats.applied > 0 {
        app.event("vault-synced", stats.applied.into());
    }
    Ok(())
}

// --------------------------------------------------------------------- pairing

fn new_code() -> String {
    let b: [u8; 8] = crypto::random_array().expect("rng");
    let n = u64::from_le_bytes(b) % 1_000_000_000;
    let s = format!("{n:09}");
    format!("{}-{}-{}", &s[..3], &s[3..6], &s[6..])
}

fn normalize_code(c: &str) -> String {
    c.chars().filter(char::is_ascii_digit).collect()
}

fn pair_key(spake: Spake2<Ed25519Group>, peer_msg: &[u8]) -> Result<Zeroizing<[u8; 32]>, String> {
    let k = spake.finish(peer_msg).map_err(|_| "pairing failed".to_string())?;
    let mut out = Zeroizing::new([0u8; 32]);
    out.copy_from_slice(k.get(..32).ok_or("pairing failed")?);
    Ok(out)
}

fn spake_start(code: &str) -> (Spake2<Ed25519Group>, Vec<u8>) {
    Spake2::<Ed25519Group>::start_symmetric(&Password::new(normalize_code(code).as_bytes()), &Identity::new(b"openpassword-pair-v1"))
}

fn serve_pairing(mut s: TcpStream, ctx: &Ctx, st: &AppState, app: &dyn Notify) -> Result<(), String> {
    // One attempt per code: whatever happens next, the code is used up.
    let code = {
        let mut g = st.lock();
        let p = g.lan.pairing.take().filter(|p| p.expires > Instant::now()).ok_or("no pairing in progress")?;
        g.lan.advertise();
        p.code
    };
    app.event("lan-status", serde_json::Value::Null);
    let (spake, msg) = spake_start(&code);
    let theirs = recv_frame(&mut s)?;
    send_frame(&mut s, &msg)?;
    let key = pair_key(spake, &theirs)?;
    let mut t = handshake(&mut s, &key, b"openpassword-pair-v1", false).map_err(|_| {
        app.event("pairing-failed", serde_json::Value::Null);
        "wrong code".to_string()
    })?;
    let (header, records) =
        crate::with_session_quiet(st, |x| Ok((x.account_header()?, x.sync_changes_for(&[])?))).map_err(|_| "locked")?;
    send_json(&mut s, &mut t, &PairOffer { header, name: ctx.name.clone(), records: Vec::new() })?;
    send_records(&mut s, &mut t, records)?;
    let joined: String = recv_json(&mut s, &mut t)?;
    app.event("pairing-done", joined.chars().take(40).collect::<String>().into());
    // Keep syncing on this device from now on.
    crate::enable_lan_setting(st);
    Ok(())
}

/// New device: finds the device showing `code` on the LAN and receives the account
/// header from it.
pub(crate) fn join(code: &str) -> Result<PairOffer, String> {
    if normalize_code(code).len() != 9 {
        return Err("bad_code".into());
    }
    let daemon = ServiceDaemon::new().map_err(e2s)?;
    let rx = daemon.browse(SERVICE).map_err(e2s)?;
    let deadline = Instant::now() + Duration::from_secs(12);
    let mut tried = std::collections::HashSet::new();
    let mut result = Err("no_device".to_string());
    while Instant::now() < deadline {
        let Ok(ev) = rx.recv_timeout(Duration::from_millis(500)) else { continue };
        let ServiceEvent::ServiceResolved(info) = ev else { continue };
        if info.get_property_val_str("p") != Some("1") {
            continue;
        }
        for ip in info.get_addresses_v4() {
            let addr = SocketAddr::V4(SocketAddrV4::new(ip, info.get_port()));
            if !tried.insert(addr) {
                continue;
            }
            if let Ok(s) = TcpStream::connect_timeout(&addr, Duration::from_secs(3)) {
                result = pair_as_client(s, code);
                if result.is_ok() {
                    let _ = daemon.shutdown();
                    return result;
                }
            }
        }
    }
    let _ = daemon.shutdown();
    result
}

fn pair_as_client(mut s: TcpStream, code: &str) -> Result<PairOffer, String> {
    timeouts(&s);
    s.write_all(&[MODE_PAIR]).map_err(e2s)?;
    let (spake, msg) = spake_start(code);
    send_frame(&mut s, &msg)?;
    let theirs = recv_frame(&mut s)?;
    let key = pair_key(spake, &theirs)?;
    let mut t = handshake(&mut s, &key, b"openpassword-pair-v1", true).map_err(|_| "wrong_code".to_string())?;
    let mut offer: PairOffer = recv_json(&mut s, &mut t).map_err(|_| "wrong_code".to_string())?;
    offer.records = recv_records(&mut s, &mut t)?;
    send_json(&mut s, &mut t, &device_name())?;
    offer.name = offer.name.chars().take(40).collect();
    Ok(offer)
}

// ------------------------------------------------------------------- commands

pub(crate) fn status(lan: &Lan) -> LanStatus {
    let pairing = lan.pairing.as_ref().filter(|p| p.expires > Instant::now());
    LanStatus {
        running: lan.running.is_some(),
        device_name: device_name(),
        last_sync: lan.last_sync,
        peers: lan.peers.values().map(|p| PeerStatus { name: p.name.clone(), last_sync: p.last_sync, error: p.last_error.clone() }).collect(),
        pairing_code: pairing.map(|p| p.code.to_string()),
        pairing_expires_in: pairing.map(|p| p.expires.saturating_duration_since(Instant::now()).as_secs()),
    }
}

/// Starts pairing mode; returns the code to type on the new device.
pub(crate) fn start_pairing(lan: &mut Lan) -> Option<String> {
    lan.running.as_ref()?;
    let code = new_code();
    lan.pairing = Some(Pairing { code: Zeroizing::new(code.clone()), expires: Instant::now() + PAIRING_TTL });
    lan.advertise();
    Some(code)
}

pub(crate) fn cancel_pairing(lan: &mut Lan) {
    lan.pairing = None;
    lan.advertise();
}

pub(crate) fn sync_soon(lan: &Lan) {
    if let Some(r) = &lan.running {
        r.ctx.wake.store(true, Ordering::SeqCst);
    }
}

// ------------------------------------------------------------------ transport

fn sync_prologue(tag: &str) -> String {
    format!("openpassword-sync-v1|{tag}")
}

fn timeouts(s: &TcpStream) {
    let _ = s.set_read_timeout(Some(Duration::from_secs(30)));
    let _ = s.set_write_timeout(Some(Duration::from_secs(30)));
    let _ = s.set_nodelay(true);
}

fn e2s(e: impl std::fmt::Display) -> String {
    e.to_string()
}

fn send_frame(s: &mut TcpStream, data: &[u8]) -> Result<(), String> {
    let len = u16::try_from(data.len()).map_err(e2s)?;
    s.write_all(&len.to_be_bytes()).map_err(e2s)?;
    s.write_all(data).map_err(e2s)
}

fn recv_frame(s: &mut TcpStream) -> Result<Vec<u8>, String> {
    let mut len = [0u8; 2];
    s.read_exact(&mut len).map_err(e2s)?;
    let mut buf = vec![0u8; u16::from_be_bytes(len) as usize];
    s.read_exact(&mut buf).map_err(e2s)?;
    Ok(buf)
}

fn handshake(s: &mut TcpStream, psk: &[u8; 32], prologue: &[u8], initiator: bool) -> Result<TransportState, String> {
    let b = Builder::new(NOISE.parse().map_err(e2s)?).psk(0, psk).map_err(e2s)?.prologue(prologue).map_err(e2s)?;
    let mut hs = if initiator { b.build_initiator() } else { b.build_responder() }.map_err(e2s)?;
    let mut buf = vec![0u8; 65535];
    if initiator {
        let n = hs.write_message(&[], &mut buf).map_err(e2s)?;
        send_frame(s, &buf[..n])?;
        let m = recv_frame(s)?;
        hs.read_message(&m, &mut buf).map_err(e2s)?;
    } else {
        let m = recv_frame(s)?;
        hs.read_message(&m, &mut buf).map_err(e2s)?;
        let n = hs.write_message(&[], &mut buf).map_err(e2s)?;
        send_frame(s, &buf[..n])?;
    }
    hs.into_transport_mode().map_err(e2s)
}

/// Encrypted message of any size: a first chunk with the length, then the data in
/// Noise-sized chunks.
fn send_msg(s: &mut TcpStream, t: &mut TransportState, data: &[u8]) -> Result<(), String> {
    if data.len() > MAX_MSG {
        return Err("message too large".into());
    }
    let mut buf = vec![0u8; 65535];
    let n = t.write_message(&(data.len() as u32).to_be_bytes(), &mut buf).map_err(e2s)?;
    send_frame(s, &buf[..n])?;
    for chunk in data.chunks(CHUNK) {
        let n = t.write_message(chunk, &mut buf).map_err(e2s)?;
        send_frame(s, &buf[..n])?;
    }
    Ok(())
}

fn recv_msg(s: &mut TcpStream, t: &mut TransportState) -> Result<Zeroizing<Vec<u8>>, String> {
    let mut buf = vec![0u8; 65535];
    let n = t.read_message(&recv_frame(s)?, &mut buf).map_err(e2s)?;
    let len = u32::from_be_bytes(buf.get(..n).and_then(|b| b.try_into().ok()).ok_or("bad length")?) as usize;
    if len > MAX_MSG {
        return Err("message too large".into());
    }
    let mut out = Zeroizing::new(Vec::with_capacity(len));
    while out.len() < len {
        let n = t.read_message(&recv_frame(s)?, &mut buf).map_err(e2s)?;
        out.extend_from_slice(&buf[..n]);
    }
    if out.len() != len {
        return Err("bad length".into());
    }
    Ok(out)
}

fn send_json<T: Serialize>(s: &mut TcpStream, t: &mut TransportState, v: &T) -> Result<(), String> {
    send_msg(s, t, &Zeroizing::new(serde_json::to_vec(v).map_err(e2s)?))
}

fn recv_json<T: for<'de> Deserialize<'de>>(s: &mut TcpStream, t: &mut TransportState) -> Result<T, String> {
    serde_json::from_slice(&recv_msg(s, t)?).map_err(e2s)
}

/// Target size of one batch of records (attachments make batches large).
const BATCH_BYTES: usize = 24 << 20;
/// Upper bound on batches per exchange (~6 GB), against a peer that never stops.
const MAX_BATCHES: u32 = 256;

/// Sends records as a count followed by batches that each fit in one message.
fn send_records(s: &mut TcpStream, t: &mut TransportState, records: Vec<SyncRecord>) -> Result<(), String> {
    let mut batches: Vec<Vec<SyncRecord>> = vec![Vec::new()];
    let mut size = 0;
    for r in records {
        let est = (r.data.len() + r.wrapped_key.len()) * 4 / 3 + 512;
        if size + est > BATCH_BYTES && !batches.last().is_some_and(Vec::is_empty) {
            batches.push(Vec::new());
            size = 0;
        }
        size += est;
        batches.last_mut().expect("non-empty").push(r);
    }
    send_json(s, t, &(batches.len() as u32))?;
    for b in &batches {
        send_json(s, t, b)?;
    }
    Ok(())
}

fn recv_records(s: &mut TcpStream, t: &mut TransportState) -> Result<Vec<SyncRecord>, String> {
    let n: u32 = recv_json(s, t)?;
    if n > MAX_BATCHES {
        return Err("too many batches".into());
    }
    let mut out = Vec::new();
    for _ in 0..n {
        let mut b: Vec<SyncRecord> = recv_json(s, t)?;
        out.append(&mut b);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pair() -> (TcpStream, TcpStream) {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let a = TcpStream::connect(l.local_addr().unwrap()).unwrap();
        let (b, _) = l.accept().unwrap();
        (a, b)
    }

    #[test]
    fn noise_channel_roundtrip_large_message() {
        let (mut a, mut b) = pair();
        let key = [7u8; 32];
        let srv = std::thread::spawn(move || {
            let mut t = handshake(&mut b, &key, b"p", false).unwrap();
            let m = recv_msg(&mut b, &mut t).unwrap();
            send_msg(&mut b, &mut t, &m).unwrap();
        });
        let mut t = handshake(&mut a, &key, b"p", true).unwrap();
        let big: Vec<u8> = (0..300_000u32).map(|i| (i % 251) as u8).collect();
        send_msg(&mut a, &mut t, &big).unwrap();
        assert_eq!(*recv_msg(&mut a, &mut t).unwrap(), big);
        srv.join().unwrap();
    }

    #[test]
    fn wrong_key_fails_handshake() {
        let (mut a, mut b) = pair();
        let srv = std::thread::spawn(move || handshake(&mut b, &[1u8; 32], b"p", false).is_err());
        let client = handshake(&mut a, &[2u8; 32], b"p", true);
        assert!(srv.join().unwrap() || client.is_err());
    }

    struct Recorder(std::sync::Mutex<Vec<String>>);
    impl Notify for Recorder {
        fn event(&self, name: &str, _: serde_json::Value) {
            self.0.lock().unwrap().push(name.to_string());
        }
    }

    fn app_state(dir: &std::path::Path, session: op_core::Session) -> AppState {
        AppState {
            inner: Arc::new(std::sync::Mutex::new(crate::Inner {
                state: VaultState::Unlocked(session),
                last_activity: Instant::now(),
                settings: Default::default(),
                failed_unlocks: 0,
                retry_after: None,
                pending_import: None,
                pending_onepassword: None,
                lan: Lan::default(),
                pending_export_file: None,
            })),
            vault_path: dir.join("unused.opvault"),
            data_dir: dir.to_path_buf(),
            browser: Default::default(),
            backups_dir: dir.join("backups"),
            settings_path: dir.join("settings.json"),
        }
    }

    fn ctx_for(st: &AppState, name: &str) -> Ctx {
        let (key, id) = crate::with_session_quiet(st, |s| Ok((*s.sync_transport_key()?.as_bytes(), s.device_id()?))).unwrap();
        Ctx { tag: discovery_tag(&key), key: Zeroizing::new(key), device_id: id, name: name.into(), stop: AtomicBool::new(false), wake: AtomicBool::new(false) }
    }

    fn titles(st: &AppState) -> Vec<String> {
        let mut v: Vec<String> = crate::with_session_quiet(st, |s| s.list_items(None)).unwrap().iter().map(|i| i.data.title.clone()).collect();
        v.sort();
        v
    }

    fn item(title: &str) -> op_core::model::ItemData {
        let mut d = op_core::model::ItemData::default();
        d.title = title.into();
        d.password = Some(format!("{title}-pw"));
        d
    }

    /// Pairing a new device over TCP, unlocking it, then syncing both ways.
    #[test]
    fn pair_then_sync_end_to_end() {
        use op_core::{VaultFile, crypto::KdfParams};
        let dir = tempfile::tempdir().unwrap();
        let pw = "correct horse battery staple";
        let (mut a, sk) = VaultFile::create(dir.path().join("a.opvault"), pw, KdfParams::MINIMUM).unwrap();
        let v = a.list_vaults().unwrap()[0].id;
        a.create_item(v, item("Amazon")).unwrap();
        let sa = app_state(dir.path(), a);
        let ctx_a = Arc::new(ctx_for(&sa, "PC-A"));
        let rec = Arc::new(Recorder(Default::default()));

        // Device A shows a code.
        let code = {
            let mut g = sa.lock();
            g.lan.pairing = Some(Pairing { code: Zeroizing::new("111-222-333".into()), expires: Instant::now() + PAIRING_TTL });
            "111-222-333"
        };
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = l.local_addr().unwrap();
        let serve_one = |l: &TcpListener| {
            let l = l.try_clone().unwrap();
            let (ctx, st, rec) = (ctx_a.clone(), sa.clone(), rec.clone());
            std::thread::spawn(move || {
                let (s, _) = l.accept().unwrap();
                serve(s, &ctx, &st, &*rec)
            })
        };

        // A wrong code fails and burns the pairing session.
        let h = serve_one(&l);
        assert!(pair_as_client(TcpStream::connect(addr).unwrap(), "999-999-999").is_err());
        assert!(h.join().unwrap().is_err());
        assert!(sa.lock().lan.pairing.is_none());

        // Right code.
        sa.lock().lan.pairing = Some(Pairing { code: Zeroizing::new(code.into()), expires: Instant::now() + PAIRING_TTL });
        let t = serve_one(&l);
        let offer = pair_as_client(TcpStream::connect(addr).unwrap(), code).unwrap();
        t.join().unwrap().unwrap();
        assert_eq!(offer.name, "PC-A");
        assert!(!offer.records.is_empty(), "the pairing carries the encrypted rows");
        let header = offer.header;
        assert!(sa.lock().settings.lan_sync);

        // New device B: master password + Secret Key, then first sync.
        op_core::sync::verify_header(&header, pw, &sk).unwrap();
        let b = VaultFile::create_replica(dir.path().join("b.opvault"), &header).unwrap().unlock(pw, &sk).unwrap();
        let sb = app_state(dir.path(), b);
        let ctx_b = ctx_for(&sb, "PC-B");
        assert_eq!(ctx_a.tag, ctx_b.tag);
        let t = serve_one(&l);
        sync_as_client(TcpStream::connect(addr).unwrap(), &ctx_b, &sb, &*rec).unwrap();
        t.join().unwrap().unwrap();
        assert_eq!(titles(&sb), ["Amazon"]);

        // Change on B travels back to A.
        crate::with_session_quiet(&sb, |s| {
            let v = s.list_vaults()?[0].id;
            s.create_item(v, item("Netflix")).map(|_| ())
        })
        .unwrap();
        let t = serve_one(&l);
        sync_as_client(TcpStream::connect(addr).unwrap(), &ctx_b, &sb, &*rec).unwrap();
        t.join().unwrap().unwrap();
        assert_eq!(titles(&sa), ["Amazon", "Netflix"]);
        assert!(rec.0.lock().unwrap().iter().any(|e| e == "vault-synced"));

        // A device of another account can't even complete the handshake.
        let (c, _) = VaultFile::create(dir.path().join("c.opvault"), pw, KdfParams::MINIMUM).unwrap();
        let sc = app_state(dir.path(), c);
        let mut ctx_c = ctx_for(&sc, "Intruder");
        ctx_c.tag = ctx_a.tag.clone(); // even knowing the public discovery tag
        let t = serve_one(&l);
        assert!(sync_as_client(TcpStream::connect(addr).unwrap(), &ctx_c, &sc, &*rec).is_err());
        let _ = t.join().unwrap();
        assert_eq!(titles(&sa), ["Amazon", "Netflix"]);
    }

    #[test]
    fn spake_codes() {
        let (a, ma) = spake_start("123-456-789");
        let (b, mb) = spake_start("123456789");
        assert_eq!(*pair_key(a, &mb).unwrap(), *pair_key(b, &ma).unwrap());
        let (a, ma) = spake_start("123-456-789");
        let (b, mb) = spake_start("123-456-780");
        assert_ne!(*pair_key(a, &mb).unwrap(), *pair_key(b, &ma).unwrap());
        let c = new_code();
        assert_eq!(normalize_code(&c).len(), 9);
    }
}
