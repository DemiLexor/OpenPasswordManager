//! Read-only access to a 1Password.com account, so people can move to OpenPassword
//! **without** an export file (1Password only exports from its desktop app, and
//! many users leave because their subscription lapsed).
//!
//! The flow mirrors what 1Password's own clients do:
//!
//! 1. `v3/auth/start` → session id + SRP parameters (registering this device if needed).
//! 2. SRP-6a with the 2SKD secret `x = HKDF(SecretKey) XOR PBKDF2(password)` → session key.
//!    The password and Secret Key never leave this computer.
//! 3. Every later request is MAC-signed and its body AES-GCM encrypted with that key.
//! 4. Optional TOTP second factor.
//! 5. Keysets are unwrapped with the master unlock key (same 2SKD), then vault keys
//!    (RSA-OAEP), then every item (AES-GCM) — all decryption happens locally.
//!
//! Protocol knowledge comes from the MIT-licensed `password-manager-access` library
//! by Dmitry Yakimenko (<https://github.com/detunized/password-manager-access>),
//! which this crate re-implements in Rust. Copyright notice: see `NOTICE`.
//!
//! Network access is limited to `https://<sign-in address>/api/` of the official
//! 1Password domains; TLS certificates are verified against the Mozilla root store.

mod client;
mod crypto;
mod keys;
mod srp;

use num_bigint::BigUint;
use serde_json::{Value, json};
use zeroize::Zeroizing;

use client::{Body, Http};
use keys::{AccountKey, AesKey, Encrypted, Keychain};

#[derive(Debug)]
pub enum Error {
    InvalidSecretKey,
    InvalidSignInAddress,
    /// Email, password or Secret Key is wrong.
    InvalidCredentials,
    InvalidTotp,
    /// The account signs in with SSO / passkey only.
    PasswordLoginUnavailable,
    Unsupported(String),
    Network(String),
    Server(String),
    Protocol(&'static str),
    Decrypt,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::InvalidSecretKey => write!(f, "the Secret Key is not valid (it starts with A3-)"),
            Error::InvalidSignInAddress => write!(f, "the sign-in address must be an official 1Password domain"),
            Error::InvalidCredentials => write!(f, "email, password or Secret Key is incorrect"),
            Error::InvalidTotp => write!(f, "the two-factor code is incorrect"),
            Error::PasswordLoginUnavailable => write!(f, "this account signs in with SSO or a passkey, which is not supported yet; use a .1pux export"),
            Error::Unsupported(s) => write!(f, "unsupported: {s}"),
            Error::Network(s) => write!(f, "network error: {s}"),
            Error::Server(s) => write!(f, "1Password: {s}"),
            Error::Protocol(s) => write!(f, "unexpected response from 1Password: {s}"),
            Error::Decrypt => write!(f, "could not decrypt data from 1Password"),
        }
    }
}
impl std::error::Error for Error {}

/// What the user types. Secrets are wiped from memory on drop.
pub struct Credentials {
    pub email: String,
    pub password: Zeroizing<String>,
    pub secret_key: Zeroizing<String>,
    /// e.g. `my.1password.com`, `acme.1password.eu`.
    pub sign_in_address: String,
}

/// Only the official cloud domains are contacted.
pub fn normalize_sign_in_address(input: &str) -> Result<String, Error> {
    let s = input.trim().to_lowercase();
    let s = s.strip_prefix("https://").unwrap_or(&s);
    let s = s.trim_end_matches('/');
    let host = if s.contains('.') { s.to_string() } else { format!("{s}.1password.com") };
    let ok_domain = ["1password.com", "1password.eu", "1password.ca"].iter().any(|d| {
        host.strip_suffix(d)
            .and_then(|sub| sub.strip_suffix('.'))
            .is_some_and(|sub| !sub.is_empty() && sub.len() <= 63 && sub.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'))
    });
    if ok_domain { Ok(host) } else { Err(Error::InvalidSignInAddress) }
}

pub enum Login {
    Done(Session),
    NeedTotp(PendingTotp),
}

/// Signed in up to the second factor.
pub struct PendingTotp {
    inner: Session,
}

pub struct Session {
    http: Http,
    creds: Credentials,
    account_key: AccountKey,
    session_id: String,
    session_key: Zeroizing<[u8; 32]>,
    keychain: Keychain,
}

/// One decrypted item: 1Password's own JSON for the overview and details.
pub struct Item {
    pub uuid: String,
    pub item_version: i64,
    pub template_uuid: String,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    pub overview: Value,
    pub details: Value,
}

/// Download progress (no names or secrets, safe to show or log).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Progress {
    /// Unlocking the account keys.
    Keys,
    /// `done` of `total` vaults downloaded, `items` decrypted so far.
    Vault { done: usize, total: usize, items: usize },
}

pub struct Vault {
    pub id: String,
    pub name: String,
    pub items: Vec<Item>,
    /// Items that could not be decrypted (reported, not fatal).
    pub undecryptable: usize,
}

/// Signs in with email + password + Secret Key.
pub fn sign_in(creds: Credentials, app_version: &str) -> Result<Login, Error> {
    let host = normalize_sign_in_address(&creds.sign_in_address)?;
    let account_key = AccountKey::parse(&creds.secret_key)?;
    let mut http = Http::new(&host, crypto::random_uuid()?);
    let email = creds.email.trim().to_string();

    // 1. Which sign-in methods does the account have?
    let methods = http.plain("POST", "v2/auth/methods", Body::Json(&json!({ "email": email })))?;
    if let Some(list) = methods.get("authMethods").and_then(Value::as_array)
        && !list.iter().any(|m| m.get("type").and_then(Value::as_str) == Some("PASSWORD+SK"))
    {
        return Err(Error::PasswordLoginUnavailable);
    }

    // 2. Start a session (registering this one-off device the first time).
    let start_body = json!({ "email": email, "skformat": account_key.format, "skid": account_key.uuid, "deviceUuid": http.device_uuid() });
    let mut start = Value::Null;
    for _ in 0..3 {
        start = http.plain("POST", "v3/auth/start", Body::Json(&start_body))?;
        let sid = start.get("sessionID").and_then(Value::as_str).unwrap_or_default().to_string();
        match start.get("status").and_then(Value::as_str) {
            Some("ok") => break,
            Some("device-not-registered") => {
                http.set_session(&sid);
                register_device(&mut http, app_version)?;
            }
            Some("device-deleted") => {
                http.set_session(&sid);
                let ep = format!("v1/device/{}/reauthorize", http.device_uuid());
                http.plain("PUT", &ep, Body::None)?;
            }
            _ => return Err(Error::Protocol("unexpected session status")),
        }
    }
    if start.get("status").and_then(Value::as_str) != Some("ok") {
        return Err(Error::Protocol("could not start a session"));
    }
    let session_id = start["sessionID"].as_str().ok_or(Error::Protocol("missing session id"))?.to_string();
    if start.get("accountKeyFormat").and_then(Value::as_str) != Some(account_key.format.as_str())
        || start.get("accountKeyUuid").and_then(Value::as_str) != Some(account_key.uuid.as_str())
    {
        return Err(Error::InvalidCredentials);
    }
    let auth = &start["userAuth"];
    let srp_method = auth.get("method").and_then(Value::as_str).unwrap_or_default();
    let alg = auth.get("alg").and_then(Value::as_str).unwrap_or_default();
    let iterations = auth.get("iterations").and_then(Value::as_u64).unwrap_or(0) as u32;
    let salt = crypto::b64(auth.get("salt").and_then(Value::as_str).ok_or(Error::Protocol("missing salt"))?)?;
    if srp_method != "SRPg-4096" {
        return Err(Error::Unsupported(format!("sign-in method {srp_method}")));
    }
    http.set_session(&session_id);

    // 3. SRP: x = Secret Key ⊕ PBKDF2(password), never sent anywhere.
    let k1 = crypto::hkdf(srp_method, &salt, crypto::normalize_username(&email).as_bytes());
    let k2 = crypto::pbes2(alg, &creds.password, &k1[..], iterations)?;
    let x = account_key.combine_with(&k2);
    let srp = srp::Client::new()?;
    let resp = http.plain("POST", "v2/auth", Body::Json(&json!({ "userA": srp::server_hex(&srp.big_a) })))?;
    let big_b = BigUint::parse_bytes(resp.get("userB").and_then(Value::as_str).ok_or(Error::Protocol("missing B"))?.as_bytes(), 16)
        .ok_or(Error::Protocol("invalid B"))?;
    let session_key = srp.session_key(&big_b, &x)?;
    let proof = srp.client_proof(&session_key, &email, &account_key.uuid, &salt, &big_b);
    http.plain("POST", "v2/auth/confirm-key", Body::Json(&json!({ "clientVerifyHash": crypto::b64url(&proof) })))?;
    http.enable_mac(&session_key[..])?;

    let mut keychain = Keychain::default();
    keychain.add_aes(&session_id, AesKey::new(&session_key[..]));
    let mut session = Session { http, creds, account_key, session_id, session_key, keychain };

    // 4. Complete; the server answers whether a second factor is required. A
    // fake server cannot produce this encrypted answer, so it also authenticates it.
    let complete = session.post_enc(
        "v2/auth/complete",
        &json!({ "client": Http::client_id(), "device": device_info(session.http.device_uuid(), app_version) }),
    )?;
    let totp = complete.get("mfa").and_then(|m| m.get("totp")).and_then(|t| t.get("enabled")).and_then(Value::as_bool) == Some(true);
    let mfa_required = complete.get("mfa").is_some_and(|m| !m.is_null());
    if mfa_required && !totp {
        return Err(Error::Unsupported("this account's two-step method (only authenticator codes are supported)".into()));
    }
    Ok(if totp { Login::NeedTotp(PendingTotp { inner: session }) } else { Login::Done(session) })
}

fn device_info(uuid: &str, app_version: &str) -> Value {
    json!({
        "uuid": uuid, "clientName": "1Password for Windows", "clientVersion": "81210036",
        "name": "OpenPassword import", "model": app_version, "osName": "Windows", "osVersion": "",
        "userAgent": "1Password for Windows/81210036",
    })
}

fn register_device(http: &mut Http, app_version: &str) -> Result<(), Error> {
    let r = http.plain("POST", "v1/device", Body::Json(&device_info(http.device_uuid(), app_version)))?;
    if r.get("success").and_then(Value::as_i64) != Some(1) {
        return Err(Error::Protocol("device registration failed"));
    }
    Ok(())
}

impl PendingTotp {
    /// Submits the 6-digit code. On a wrong code the pending login is handed back so
    /// the user can retry.
    pub fn submit(mut self, code: &str) -> Result<Session, (Error, Option<Box<PendingTotp>>)> {
        let code: String = code.chars().filter(char::is_ascii_digit).collect();
        if code.len() < 6 {
            return Err((Error::InvalidTotp, Some(Box::new(self))));
        }
        let payload = json!({ "sessionID": self.inner.session_id, "client": Http::client_id(), "totp": { "code": code } });
        match self.inner.post_enc("v1/auth/mfa", &payload) {
            Ok(_) => Ok(self.inner),
            Err(Error::InvalidCredentials) => Err((Error::InvalidTotp, Some(Box::new(self)))),
            Err(e) => Err((e, None)),
        }
    }
}

impl Session {
    fn post_enc(&mut self, endpoint: &str, payload: &Value) -> Result<Value, Error> {
        let key = *self.session_key;
        let r = self.http.post_encrypted(endpoint, payload, &self.session_id, &key, &self.keychain);
        let mut key = key;
        zeroize::Zeroize::zeroize(&mut key);
        r
    }

    /// Downloads and decrypts every vault the user can read.
    pub fn download(&mut self) -> Result<Vec<Vault>, Error> {
        self.download_with_progress(|_| {})
    }

    /// Like [`Session::download`], reporting progress as it goes.
    pub fn download_with_progress(&mut self, mut progress: impl FnMut(Progress)) -> Result<Vec<Vault>, Error> {
        progress(Progress::Keys);
        let account = self.http.get_encrypted("v1/account?attrs=me,vaults", &self.keychain)?;
        let keysets = self.http.get_encrypted("v1/account/keysets", &self.keychain)?;
        unlock_keysets(&mut self.keychain, &self.creds.email, &self.creds.password, &self.account_key, &keysets)?;

        let list: Vec<&Value> = account.get("vaults").and_then(Value::as_array).into_iter().flatten().collect();
        let total = list.len();
        let mut items = 0;
        let mut out = Vec::new();
        for (i, v) in list.into_iter().enumerate() {
            progress(Progress::Vault { done: i, total, items });
            let Some((id, name)) = open_vault(&mut self.keychain, v)? else { continue };
            let mut vault = Vault { id: id.clone(), name, items: Vec::new(), undecryptable: 0 };
            let mut batch = 0i64;
            for _ in 0..10_000 {
                let r = self.http.get_encrypted(&format!("v1/vault/{id}/{batch}/items"), &self.keychain)?;
                match decrypt_batch(&self.keychain, &r, &mut vault) {
                    Some(next) if next != batch => batch = next,
                    _ => break,
                }
            }
            items += vault.items.len();
            out.push(vault);
        }
        progress(Progress::Vault { done: total, total, items });
        Ok(out)
    }

    /// Ends the session on the server (best effort).
    pub fn sign_out(mut self) {
        let _ = self.http.plain("PUT", "v1/session/signout", Body::None);
    }
}


/// Unwraps the account's keysets: the master unlock key (2SKD) opens the primary
/// keyset; each keyset may open others (breadth-first).
fn unlock_keysets(keychain: &mut Keychain, email: &str, password: &str, account_key: &AccountKey, keysets: &Value) -> Result<(), Error> {
    let list = keysets.get("keysets").and_then(Value::as_array).ok_or(Error::Protocol("missing keysets"))?;
    let master = list
        .iter()
        .filter(|k| k.get("encryptedBy").and_then(Value::as_str) == Some("mp"))
        .max_by_key(|k| k.get("sn").and_then(Value::as_i64).unwrap_or(0))
        .ok_or(Error::Protocol("master keyset not found"))?;
    let sym = &master["encSymKey"];
    let alg = sym.get("alg").and_then(Value::as_str).unwrap_or_default();
    let iterations = sym.get("p2c").and_then(Value::as_u64).unwrap_or(0) as u32;
    let salt = crypto::b64(sym.get("p2s").and_then(Value::as_str).ok_or(Error::Protocol("missing p2s"))?)?;
    if !alg.starts_with("PBES2g-") {
        return Err(Error::Unsupported(format!("key derivation {alg}")));
    }
    let k1 = crypto::hkdf(alg, &salt, crypto::normalize_username(email).as_bytes());
    let k2 = crypto::pbes2(alg, password, &k1[..], iterations)?;
    let muk = account_key.combine_with(&k2);
    keychain.add_aes("mp", AesKey::new(&muk[..]));

    let encrypted_by = |k: &Value| -> String {
        match k.get("encryptedBy").and_then(Value::as_str) {
            Some(s) if !s.is_empty() => s.to_string(),
            _ => k["encSymKey"].get("kid").and_then(Value::as_str).unwrap_or_default().to_string(),
        }
    };
    let mut queue = std::collections::VecDeque::from(["mp".to_string()]);
    let mut done = std::collections::HashSet::new();
    while let Some(parent) = queue.pop_front() {
        for k in list.iter().filter(|k| encrypted_by(k) == parent) {
            let Some(id) = k.get("uuid").and_then(Value::as_str) else { continue };
            if !done.insert(id.to_string()) {
                continue;
            }
            let sym = Encrypted::parse(&k["encSymKey"])?;
            if !keychain.can_decrypt(&sym) {
                continue;
            }
            // A wrong password surfaces here as a GCM failure on the primary keyset.
            let sym_kid = keychain.unwrap_aes(&sym).map_err(|e| if parent == "mp" { Error::InvalidCredentials } else { e })?;
            if let Some(pri) = k.get("encPriKey").filter(|p| !p.is_null()) {
                keychain.unwrap_rsa(&Encrypted::parse(pri)?)?;
            }
            queue.push_back(id.to_string());
            if sym_kid != id {
                queue.push_back(sym_kid);
            }
        }
    }
    Ok(())
}

/// Unwraps a vault key we have read access to and decrypts the vault name.
/// `None` if the vault is not readable with our keys.
fn open_vault(keychain: &mut Keychain, v: &Value) -> Result<Option<(String, String)>, Error> {
    let Some(id) = v.get("uuid").and_then(Value::as_str) else { return Ok(None) };
    let mut unlocked = false;
    for acc in v.get("access").and_then(Value::as_array).into_iter().flatten() {
        const READ: i64 = 32;
        if acc.get("acl").and_then(Value::as_i64).unwrap_or(0) & READ == 0 {
            continue;
        }
        let Some(enc) = acc.get("encVaultKey").map(Encrypted::parse).transpose()? else { continue };
        if keychain.can_decrypt(&enc) && keychain.unwrap_aes(&enc).is_ok() {
            unlocked = true;
            break;
        }
    }
    if !unlocked {
        return Ok(None);
    }
    let name = v
        .get("encAttrs")
        .map(Encrypted::parse)
        .transpose()?
        .and_then(|e| keychain.decrypt_json(&e).ok())
        .and_then(|a| a.get("name").and_then(Value::as_str).map(str::to_string))
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(|| "1Password".into());
    Ok(Some((id.to_string(), name)))
}

/// Decrypts one `v1/vault/{id}/{n}/items` batch into `vault`. Returns the next
/// batch version, or `None` when the listing is complete.
fn decrypt_batch(keychain: &Keychain, r: &Value, vault: &mut Vault) -> Option<i64> {
    for it in r.get("items").and_then(Value::as_array).into_iter().flatten() {
        if it.get("trashed").and_then(Value::as_str) == Some("Y") {
            continue;
        }
        let dec = |k: &str| -> Option<Value> { keychain.decrypt_json(&Encrypted::parse(it.get(k)?).ok()?).ok() };
        match (dec("encOverview"), dec("encDetails")) {
            (Some(overview), Some(details)) => vault.items.push(Item {
                uuid: it.get("uuid").and_then(Value::as_str).unwrap_or_default().to_string(),
                item_version: it.get("itemVersion").and_then(Value::as_i64).unwrap_or(0),
                template_uuid: it.get("templateUuid").and_then(Value::as_str).unwrap_or("001").to_string(),
                created_at: it.get("createdAt").and_then(Value::as_str).map(str::to_string),
                updated_at: it.get("updatedAt").and_then(Value::as_str).map(str::to_string),
                overview,
                details,
            }),
            _ => vault.undecryptable += 1,
        }
    }
    if r.get("batchComplete").and_then(Value::as_bool).unwrap_or(true) {
        None
    } else {
        r.get("contentVersion").and_then(Value::as_i64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sign_in_address_is_restricted_to_1password() {
        assert_eq!(normalize_sign_in_address("my").unwrap(), "my.1password.com");
        assert_eq!(normalize_sign_in_address("https://Acme.1Password.EU/").unwrap(), "acme.1password.eu");
        assert_eq!(normalize_sign_in_address("team-x.1password.ca").unwrap(), "team-x.1password.ca");
        for bad in ["evil.com", "1password.com", "my.1password.com.evil.com", "a.b.1password.com", "x_y.1password.com", "my.1password.com:8443"] {
            assert!(normalize_sign_in_address(bad).is_err(), "{bad}");
        }
    }
}

#[cfg(test)]
mod derivation_vectors {
    use super::*;

    /// Master unlock key = 2SKD(password, Secret Key). Expected values were produced by
    /// 1Password's own web client (published as test vectors alongside other importers).
    fn muk(password: &str) -> String {
        let account_key = AccountKey::parse("A3-RTN9SA-DY9445Y5FF96X6E7B5GPFA95R9").unwrap();
        let salt = crypto::b64("i2enf0xq-XPKCFFf5UZqNQ").unwrap();
        let alg = "PBES2g-HS256";
        let k1 = crypto::hkdf(alg, &salt, crypto::normalize_username("Test.User@Example.COM").as_bytes());
        let k2 = crypto::pbes2(alg, password, &k1[..], 1000).unwrap();
        data_encoding::HEXLOWER.encode(&account_key.combine_with(&k2)[..])
    }

    #[test]
    fn matches_1password_web_client() {
        assert_eq!(muk("correct horse battery"), "526396d9bf304a79dd823fc5e7a6547e89b01f568f84c7c2af4aab87ac8b7825");
        // NFKD: precomposed and decomposed "é" derive the same key...
        assert_eq!(muk("Caf\u{e9}-Muffin-7742"), "61481afbc8ced0b13a73674eb67cf15f31d6c3efc12281488f2340bbbe4aaacb");
        assert_eq!(muk("Cafe\u{301}-Muffin-7742"), "61481afbc8ced0b13a73674eb67cf15f31d6c3efc12281488f2340bbbe4aaacb");
        // ...ligatures are decomposed and surrounding whitespace is trimmed.
        assert_eq!(muk("Zebra-Mu\u{fb03}n-7742"), "9db0b5d5866e8f7de61d307d3faf1e59f3b079605871b02e5ef30997eac1e036");
        assert_eq!(muk(" \t Zebra-Muffin-7742 \n"), "9db0b5d5866e8f7de61d307d3faf1e59f3b079605871b02e5ef30997eac1e036");
    }
}

/// End-to-end decryption of a real (re-keyed) 1Password account capture.
/// The capture is not shipped; point `OP1P_FIXTURES` at a folder with
/// `account-response.json`, `keysets-response.json` and `vault-<uuid>-items-response.json`.
#[cfg(test)]
mod captured_account {
    use super::*;

    #[test]
    fn decrypts_keysets_vaults_and_items() {
        let Ok(dir) = std::env::var("OP1P_FIXTURES") else {
            eprintln!("OP1P_FIXTURES not set; skipping");
            return;
        };
        let read = |f: &str| -> Value { serde_json::from_slice(&std::fs::read(format!("{dir}/{f}")).unwrap()).unwrap() };
        let account = read("account-response.json");
        let keysets = read("keysets-response.json");
        let ak = AccountKey::parse("A3-ABCDEF-GHJKLM-NPQRS-TVWXY-Z2345-6789A").unwrap();

        let mut wrong = Keychain::default();
        assert!(matches!(unlock_keysets(&mut wrong, "user@example.com", "nope", &ak, &keysets), Err(Error::InvalidCredentials)));

        let mut kc = Keychain::default();
        unlock_keysets(&mut kc, "user@example.com", "password", &ak, &keysets).unwrap();
        let mut total = 0;
        for v in account["vaults"].as_array().unwrap() {
            let Some((id, name)) = open_vault(&mut kc, v).unwrap() else { continue };
            let mut vault = Vault { id: id.clone(), name, items: Vec::new(), undecryptable: 0 };
            let batch = read(&format!("vault-{id}-items-response.json"));
            assert_eq!(decrypt_batch(&kc, &batch, &mut vault), None);
            eprintln!("vault {:?}: {} items, {} undecryptable", vault.name, vault.items.len(), vault.undecryptable);
            assert_eq!(vault.undecryptable, 0);
            assert!(vault.items.iter().all(|i| i.overview.get("title").is_some()));
            total += vault.items.len();
        }
        assert!(total > 0);
    }
}

#[cfg(test)]
#[test]
#[ignore = "dev helper: dumps the structure of the captured items"]
fn dump_captured_structure() {
    let dir = std::env::var("OP1P_FIXTURES").unwrap();
    let read = |f: &str| -> Value { serde_json::from_slice(&std::fs::read(format!("{dir}/{f}")).unwrap()).unwrap() };
    let ak = AccountKey::parse("A3-ABCDEF-GHJKLM-NPQRS-TVWXY-Z2345-6789A").unwrap();
    let mut kc = Keychain::default();
    unlock_keysets(&mut kc, "user@example.com", "password", &ak, &read("keysets-response.json")).unwrap();
    for v in read("account-response.json")["vaults"].as_array().unwrap() {
        let Some((id, _)) = open_vault(&mut kc, v).unwrap() else { continue };
        let mut vault = Vault { id: String::new(), name: String::new(), items: Vec::new(), undecryptable: 0 };
        decrypt_batch(&kc, &read(&format!("vault-{id}-items-response.json")), &mut vault);
        for i in vault.items {
            println!("== {} {}", i.template_uuid, serde_json::to_string(&i.overview).unwrap());
            println!("   {}", serde_json::to_string(&i.details).unwrap().chars().take(900).collect::<String>());
        }
    }
}

/// Live sign-in against a real account. Credentials come only from the environment
/// (`OP1P_EMAIL`, `OP1P_PASSWORD`, `OP1P_SECRET_KEY`, `OP1P_ADDRESS`, optional `OP1P_TOTP`);
/// only counts are printed.
#[cfg(test)]
mod live {
    use super::*;

    #[test]
    #[ignore = "network + real account"]
    fn live_sign_in_and_download() {
        let env = |k: &str| std::env::var(k).unwrap_or_else(|_| panic!("{k} not set"));
        let creds = Credentials {
            email: env("OP1P_EMAIL"),
            password: Zeroizing::new(env("OP1P_PASSWORD")),
            secret_key: Zeroizing::new(env("OP1P_SECRET_KEY")),
            sign_in_address: env("OP1P_ADDRESS"),
        };
        let mut session = match sign_in(creds, "0.1.0") {
            Ok(Login::Done(s)) => s,
            Ok(Login::NeedTotp(p)) => {
                eprintln!("account requires TOTP");
                let code = std::env::var("OP1P_TOTP").expect("set OP1P_TOTP");
                p.submit(&code).map_err(|(e, _)| e).unwrap()
            }
            Err(e) => panic!("sign-in failed: {e:?}"),
        };
        eprintln!("signed in");
        let vaults = session.download().map_err(|e| format!("{e:?}")).unwrap();
        for v in &vaults {
            eprintln!("vault: {} items, {} undecryptable", v.items.len(), v.undecryptable);
        }
        session.sign_out();
    }

    /// Counts passkeys and file attachments; prints numbers only.
    #[test]
    #[ignore = "network + real account"]
    fn live_count_files_and_passkeys() {
        let env = |k: &str| std::env::var(k).unwrap_or_else(|_| panic!("{k} not set"));
        let creds = Credentials {
            email: env("OP1P_EMAIL"),
            password: Zeroizing::new(env("OP1P_PASSWORD")),
            secret_key: Zeroizing::new(env("OP1P_SECRET_KEY")),
            sign_in_address: env("OP1P_ADDRESS"),
        };
        let Ok(Login::Done(mut session)) = sign_in(creds, "0.1.0") else { panic!("sign-in") };
        let vaults = session.download().unwrap();
        let (mut docs, mut passkeys, mut with_key) = (0, 0, 0);
        for it in vaults.iter().flat_map(|v| &v.items) {
            let d = &it.details;
            if d.get("documentAttributes").is_some_and(|x| !x.is_null()) || d.to_string().contains("\"documentId\"") {
                docs += 1;
            }
            if let Some(pk) = d.get("passkey").filter(|x| !x.is_null()) {
                passkeys += 1;
                with_key += usize::from(pk.get("privateKey").and_then(Value::as_str).is_some_and(|k| !k.is_empty()));
            }
        }
        eprintln!("items with files: {docs}; passkeys: {passkeys} ({with_key} with private key)");
        session.sign_out();
    }
}
