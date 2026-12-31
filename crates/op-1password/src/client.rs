//! HTTP layer: session headers, `X-AgileBits-MAC` request signing and the
//! encrypted request/response envelopes.

use std::time::Duration;

use serde_json::Value;
use zeroize::Zeroizing;

use crate::Error;
use crate::crypto::{b64url, hmac_sha256};
use crate::keys::{Encrypted, Keychain};

/// Largest response we accept (a vault batch is far smaller; this only bounds memory).
const MAX_BODY: u64 = 64 * 1024 * 1024;
const SESSION_HMAC_SECRET: &[u8] = b"He never wears a Mac, in the pouring rain. Very strange.";

// 1Password's servers only talk to known clients, so — like every other importer
// (Bitwarden, the MIT `password-manager-access` library) — we present the desktop
// app's client identity. The device we register is honestly named "OpenPassword".
const CLIENT_NAME: &str = "1Password for Windows";
const CLIENT_VERSION: &str = "81210036";
const HTTP_LIB: &str = "reqwest|0.12.24";
const OS_SUFFIX: &str = "Windows|25H2 11.0.26200|x86_64";

pub(crate) struct Http {
    agent: ureq::Agent,
    base: String,
    host: String,
    device_uuid: String,
    session_id: Option<String>,
    mac: Option<Mac>,
}

struct Mac {
    salt: [u8; 32],
    request_id: u32,
}

pub(crate) enum Body<'a> {
    None,
    Json(&'a Value),
}

impl Http {
    pub fn new(host: &str, device_uuid: String) -> Self {
        let agent = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .https_only(true)
            .max_redirects(0)
            .timeout_connect(Some(Duration::from_secs(15)))
            .timeout_global(Some(Duration::from_secs(90)))
            .build()
            .new_agent();
        Http { agent, base: format!("https://{host}/api/"), host: host.to_string(), device_uuid, session_id: None, mac: None }
    }

    pub fn client_id() -> String {
        format!("{CLIENT_NAME}/{CLIENT_VERSION}")
    }

    pub fn device_uuid(&self) -> &str {
        &self.device_uuid
    }

    pub fn set_session(&mut self, id: &str) {
        self.session_id = Some(id.to_string());
    }

    /// From now on every request carries a MAC keyed by the SRP session key.
    pub fn enable_mac(&mut self, session_key: &[u8]) -> Result<(), Error> {
        let seed = crate::crypto::random_bytes::<4>()?;
        self.mac = Some(Mac { salt: hmac_sha256(session_key, SESSION_HMAC_SECRET), request_id: u32::from_le_bytes(seed) });
        Ok(())
    }

    fn signature(&mut self, method: &str, path_and_query: &str) -> Option<String> {
        let session = self.session_id.clone()?;
        let mac = self.mac.as_mut()?;
        let id = mac.request_id;
        mac.request_id = mac.request_id.wrapping_add(1);
        let (path, query) = path_and_query.split_once('?').unwrap_or((path_and_query, ""));
        let msg = format!("{session}|{method}|{}/api/{path}?{query}|v1|{id}", self.host);
        let h = hmac_sha256(&mac.salt, msg.as_bytes());
        Some(format!("v1|{id}|{}", b64url(&h[..12])))
    }

    /// Performs a request and returns `(status, parsed JSON body)`.
    pub fn request(&mut self, method: &str, endpoint: &str, body: Body<'_>) -> Result<(u16, Value), Error> {
        let url = format!("{}{endpoint}", self.base);
        let op_ua = format!("1|W|{CLIENT_VERSION}|{}|||{HTTP_LIB}|{OS_SUFFIX}", self.device_uuid);
        let mac = self.signature(method, endpoint);
        let session = self.session_id.clone();
        macro_rules! headers {
            ($r:expr) => {{
                let mut r = $r
                    .header("X-AgileBits-Client", Self::client_id())
                    .header("User-Agent", format!("{CLIENT_NAME}/{CLIENT_VERSION}"))
                    .header("Op-User-Agent", op_ua.clone())
                    .header("Accept", "application/json");
                if let Some(s) = &session {
                    r = r.header("X-AgileBits-Session-ID", s.clone());
                }
                if let Some(m) = &mac {
                    r = r.header("X-AgileBits-MAC", m.clone());
                }
                r
            }};
        }
        let res = match (method, body) {
            ("GET", _) => headers!(self.agent.get(&url)).call(),
            ("POST", Body::Json(v)) => headers!(self.agent.post(&url)).send_json(v),
            ("PUT", Body::Json(v)) => headers!(self.agent.put(&url)).send_json(v),
            ("PUT", Body::None) => headers!(self.agent.put(&url)).send_empty(),
            ("POST", Body::None) => headers!(self.agent.post(&url)).send_empty(),
            _ => return Err(Error::Protocol("unsupported HTTP method")),
        };
        let mut res = res.map_err(|e| Error::Network(e.to_string()))?;
        let status = res.status().as_u16();
        let text = Zeroizing::new(
            res.body_mut().with_config().limit(MAX_BODY).read_to_string().map_err(|e| Error::Network(e.to_string()))?,
        );
        let json = if text.trim().is_empty() { Value::Null } else { serde_json::from_str(&text).unwrap_or(Value::Null) };
        Ok((status, json))
    }

    /// Request whose 2xx JSON body is returned as is; errors are mapped.
    pub fn plain(&mut self, method: &str, endpoint: &str, body: Body<'_>) -> Result<Value, Error> {
        let (status, json) = self.request(method, endpoint, body)?;
        if (200..300).contains(&status) {
            return Ok(json);
        }
        Err(server_error(status, &json))
    }

    /// GET whose response is an encrypted envelope under the session key.
    pub fn get_encrypted(&mut self, endpoint: &str, keychain: &Keychain) -> Result<Value, Error> {
        let env = self.plain("GET", endpoint, Body::None)?;
        decrypt_response(&env, keychain)
    }

    /// POST of an encrypted JSON payload; the response is encrypted too.
    pub fn post_encrypted(&mut self, endpoint: &str, payload: &Value, session_id: &str, key: &[u8], keychain: &Keychain) -> Result<Value, Error> {
        let pt = Zeroizing::new(serde_json::to_vec(payload).map_err(|_| Error::Protocol("serialize"))?);
        let sealed = Encrypted::seal(session_id, key, &pt)?;
        let env = self.plain("POST", endpoint, Body::Json(&sealed))?;
        decrypt_response(&env, keychain)
    }
}

fn decrypt_response(env: &Value, keychain: &Keychain) -> Result<Value, Error> {
    let v = keychain.decrypt_json(&Encrypted::parse(env)?)?;
    if let Some(code) = v.get("errorCode").and_then(Value::as_i64) {
        return Err(code_error(code));
    }
    Ok(v)
}

fn code_error(code: i64) -> Error {
    match code {
        102 => Error::InvalidCredentials,
        _ => Error::Server(format!("error code {code}")),
    }
}

pub(crate) fn server_error(status: u16, json: &Value) -> Error {
    if let Some(code) = json.get("errorCode").and_then(Value::as_i64) {
        return code_error(code);
    }
    match status {
        401 => Error::InvalidCredentials,
        429 => Error::Server("too many requests, try again later".into()),
        500..=599 => Error::Server(format!("1Password is unavailable (HTTP {status})")),
        _ => {
            let reason = json.get("reason").and_then(Value::as_str).unwrap_or("unexpected response");
            Error::Server(format!("HTTP {status}: {reason}"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mac_signature_format_and_counter() {
        let mut h = Http::new("my.1password.com", "dev".into());
        assert!(h.signature("GET", "v1/account").is_none(), "no MAC before the session key exists");
        h.set_session("SESSION");
        h.enable_mac(&[3u8; 32]).unwrap();
        let a = h.signature("GET", "v1/account?attrs=me").unwrap();
        let b = h.signature("GET", "v1/account?attrs=me").unwrap();
        let pa: Vec<&str> = a.split('|').collect();
        let pb: Vec<&str> = b.split('|').collect();
        assert_eq!(pa[0], "v1");
        assert_eq!(pa[2].len(), 16, "12 bytes, base64url");
        assert_eq!(pb[1].parse::<u32>().unwrap(), pa[1].parse::<u32>().unwrap().wrapping_add(1));
        assert_ne!(pa[2], pb[2]);
    }

    #[test]
    fn error_mapping() {
        assert!(matches!(server_error(400, &serde_json::json!({"errorCode": 102})), Error::InvalidCredentials));
        assert!(matches!(server_error(401, &Value::Null), Error::InvalidCredentials));
        assert!(matches!(server_error(503, &Value::Null), Error::Server(_)));
    }
}
