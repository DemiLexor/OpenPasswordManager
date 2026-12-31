//! Passkeys (WebAuthn, ES256): creating new credentials and signing sign-in
//! assertions with the passkeys stored in the vault, for the browser extension.
//!
//! The private key never leaves the core. Callers pass the *origin* of the page as
//! established by the browser (not by the page) and the core checks that the relying
//! party id belongs to it, as browsers do: `rpId` must be the page's host or a
//! registrable parent of it (`login.example.com` may use `example.com`, never `com`).

use p256::ecdsa::signature::Signer;
use p256::ecdsa::{Signature, SigningKey, VerifyingKey};
use serde::Serialize;
use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

use crate::crypto;
use crate::error::{Error, Result};
use crate::model::Passkey;
use crate::now_unix;

/// AAGUID that identifies OpenPassword as the authenticator ("OpenPassword" + v1).
pub const AAGUID: [u8; 16] = *b"OpenPasswordv1\0\0";

const FLAG_UP: u8 = 0x01;
const FLAG_UV: u8 = 0x04;
const FLAG_BE: u8 = 0x08;
const FLAG_BS: u8 = 0x10;
const FLAG_AT: u8 = 0x40;
/// COSE algorithm id of ES256.
pub const ES256: i64 = -7;

fn b64url(b: &[u8]) -> String {
    data_encoding::BASE64URL_NOPAD.encode(b)
}

/// Lenient base64 / base64url decoder (with or without padding).
pub fn b64_any(s: &str) -> Result<Vec<u8>> {
    let t: String = s.trim().chars().filter(|c| !c.is_whitespace()).collect();
    let t = t.trim_end_matches('=').replace('+', "-").replace('/', "_");
    data_encoding::BASE64URL_NOPAD.decode(t.as_bytes()).map_err(|_| Error::InvalidParams("bad base64".into()))
}

/// Host of an `https://` origin (or `http://localhost` for development).
fn origin_host(origin: &str) -> Result<String> {
    let (scheme, rest) = origin.split_once("://").ok_or_else(|| Error::InvalidParams("bad origin".into()))?;
    let host_port = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host = host_port.rsplit_once(':').map_or(host_port, |(h, p)| if p.chars().all(|c| c.is_ascii_digit()) { h } else { host_port });
    let host = host.to_ascii_lowercase();
    match scheme {
        "https" => Ok(host),
        "http" if host == "localhost" => Ok(host),
        _ => Err(Error::InvalidParams("passkeys need https".into())),
    }
}

/// True if a page at `origin` may use credentials of `rp_id`.
pub fn rp_id_allowed(origin: &str, rp_id: &str) -> bool {
    let Ok(host) = origin_host(origin) else { return false };
    let rp = rp_id.trim().to_ascii_lowercase();
    if rp.is_empty() || rp.parse::<std::net::IpAddr>().is_ok() != host.parse::<std::net::IpAddr>().is_ok() {
        return false;
    }
    if host == rp {
        return true;
    }
    if !host.ends_with(&format!(".{rp}")) {
        return false;
    }
    // The rpId must not be a public suffix (`co.uk`, `github.io`…).
    match psl::suffix(rp.as_bytes()) {
        Some(sfx) => sfx.as_bytes() != rp.as_bytes(),
        None => false,
    }
}

/// Raw P-256 private scalar of a stored passkey, whatever the source format.
fn signing_key(pk: &Passkey) -> Result<SigningKey> {
    let raw = pk.private_key.trim();
    let scalar: Zeroizing<Vec<u8>> = if raw.starts_with('{') {
        let jwk: serde_json::Value = serde_json::from_str(raw)?;
        if jwk.get("crv").and_then(|v| v.as_str()).is_some_and(|c| c != "P-256") {
            return Err(Error::InvalidParams("unsupported passkey curve".into()));
        }
        Zeroizing::new(b64_any(jwk.get("d").and_then(|v| v.as_str()).ok_or_else(|| Error::InvalidParams("jwk without d".into()))?)?)
    } else {
        let der = Zeroizing::new(b64_any(raw)?);
        if der.len() == 32 { der } else { Zeroizing::new(pkcs8_scalar(&der)?.to_vec()) }
    };
    SigningKey::from_slice(&scalar).map_err(|_| Error::InvalidParams("bad passkey key".into()))
}

/// The 32-byte private key inside a PKCS#8 (or SEC1) EC P-256 key: the OCTET STRING
/// that follows `version 1` in the ECPrivateKey structure.
fn pkcs8_scalar(der: &[u8]) -> Result<&[u8]> {
    const MARK: [u8; 5] = [0x02, 0x01, 0x01, 0x04, 0x20];
    let at = der.windows(MARK.len()).position(|w| w == MARK).ok_or_else(|| Error::InvalidParams("unsupported passkey key".into()))?;
    der.get(at + MARK.len()..at + MARK.len() + 32).ok_or_else(|| Error::InvalidParams("truncated passkey key".into()))
}

fn pkcs8_der(scalar: &[u8], public: &[u8]) -> Vec<u8> {
    // PrivateKeyInfo { v0, ecPublicKey/prime256v1, OCTET STRING(ECPrivateKey { v1, d, [1] pub }) }
    let mut ec = vec![0x30, 0x00, 0x02, 0x01, 0x01, 0x04, 0x20];
    ec.extend_from_slice(scalar);
    ec.extend_from_slice(&[0xa1, 0x44, 0x03, 0x42, 0x00]);
    ec.extend_from_slice(public);
    ec[1] = (ec.len() - 2) as u8;
    let mut out = vec![0x30, 0x81, 0x00, 0x02, 0x01, 0x00];
    out.extend_from_slice(&[0x30, 0x13, 0x06, 0x07, 0x2a, 0x86, 0x48, 0xce, 0x3d, 0x02, 0x01, 0x06, 0x08, 0x2a, 0x86, 0x48, 0xce, 0x3d, 0x03, 0x01, 0x07]);
    out.push(0x04);
    out.push(ec.len() as u8);
    out.extend_from_slice(&ec);
    out[2] = (out.len() - 3) as u8;
    out
}

/// Uncompressed SEC1 public key (65 bytes).
fn public_point(sk: &SigningKey) -> Vec<u8> {
    VerifyingKey::from(sk).to_sec1_point(false).as_bytes().to_vec()
}

/// SubjectPublicKeyInfo DER of the public key (what `getPublicKey()` returns).
pub fn spki_der(point: &[u8]) -> Vec<u8> {
    let mut out = vec![0x30, 0x59, 0x30, 0x13, 0x06, 0x07, 0x2a, 0x86, 0x48, 0xce, 0x3d, 0x02, 0x01, 0x06, 0x08, 0x2a, 0x86, 0x48, 0xce, 0x3d, 0x03, 0x01, 0x07, 0x03, 0x42, 0x00];
    out.extend_from_slice(point);
    out
}

// ------------------------------------------------------------------ minimal CBOR

enum Cbor<'a> {
    Int(i64),
    Bytes(&'a [u8]),
    Text(&'a str),
    Map(Vec<(Cbor<'a>, Cbor<'a>)>),
}

fn cbor_head(out: &mut Vec<u8>, major: u8, n: u64) {
    let m = major << 5;
    match n {
        0..=23 => out.push(m | n as u8),
        24..=0xff => out.extend_from_slice(&[m | 24, n as u8]),
        0x100..=0xffff => {
            out.push(m | 25);
            out.extend_from_slice(&(n as u16).to_be_bytes());
        }
        _ => {
            out.push(m | 26);
            out.extend_from_slice(&(n as u32).to_be_bytes());
        }
    }
}

fn cbor(out: &mut Vec<u8>, v: &Cbor) {
    match v {
        Cbor::Int(i) if *i >= 0 => cbor_head(out, 0, *i as u64),
        Cbor::Int(i) => cbor_head(out, 1, (-1 - *i) as u64),
        Cbor::Bytes(b) => {
            cbor_head(out, 2, b.len() as u64);
            out.extend_from_slice(b);
        }
        Cbor::Text(t) => {
            cbor_head(out, 3, t.len() as u64);
            out.extend_from_slice(t.as_bytes());
        }
        Cbor::Map(entries) => {
            cbor_head(out, 5, entries.len() as u64);
            for (k, v) in entries {
                cbor(out, k);
                cbor(out, v);
            }
        }
    }
}

/// COSE_Key of an ES256 public key (canonical key order 1, 3, -1, -2, -3).
fn cose_key(point: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    cbor(
        &mut out,
        &Cbor::Map(vec![
            (Cbor::Int(1), Cbor::Int(2)),
            (Cbor::Int(3), Cbor::Int(ES256)),
            (Cbor::Int(-1), Cbor::Int(1)),
            (Cbor::Int(-2), Cbor::Bytes(&point[1..33])),
            (Cbor::Int(-3), Cbor::Bytes(&point[33..65])),
        ]),
    );
    out
}

fn client_data(kind: &str, challenge_b64: &str, origin: &str) -> Result<Vec<u8>> {
    // Re-encode so the challenge is canonical base64url, as browsers emit it.
    let challenge = b64url(&b64_any(challenge_b64)?);
    let origin = origin.trim_end_matches('/');
    Ok(serde_json::to_vec(&serde_json::json!({
        "type": kind,
        "challenge": challenge,
        "origin": origin,
        "crossOrigin": false,
    }))?)
}

fn auth_data(rp_id: &str, flags: u8, attested: Option<&[u8]>) -> Vec<u8> {
    let mut out = Sha256::digest(rp_id.as_bytes()).to_vec();
    out.push(flags);
    out.extend_from_slice(&0u32.to_be_bytes()); // signature counter: 0 for synced passkeys
    if let Some(a) = attested {
        out.extend_from_slice(a);
    }
    out
}

/// Everything the page needs to build a `PublicKeyCredential` (all base64url).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Assertion {
    pub credential_id: String,
    pub client_data_json: String,
    pub authenticator_data: String,
    pub signature: String,
    pub user_handle: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Attestation {
    pub credential_id: String,
    pub client_data_json: String,
    pub attestation_object: String,
    pub authenticator_data: String,
    pub public_key: String,
    pub public_key_algorithm: i64,
}

/// Signs a sign-in (`navigator.credentials.get`) for `origin` with a stored passkey.
pub fn assert(pk: &Passkey, origin: &str, challenge_b64: &str) -> Result<Assertion> {
    if !rp_id_allowed(origin, &pk.rp_id) {
        return Err(Error::InvalidParams("passkey belongs to another site".into()));
    }
    let sk = signing_key(pk)?;
    let cdj = client_data("webauthn.get", challenge_b64, origin)?;
    let ad = auth_data(&pk.rp_id.to_ascii_lowercase(), FLAG_UP | FLAG_UV | FLAG_BE | FLAG_BS, None);
    let mut msg = ad.clone();
    msg.extend_from_slice(&Sha256::digest(&cdj));
    let sig: Signature = sk.sign(&msg);
    Ok(Assertion {
        credential_id: b64url(&b64_any(&pk.credential_id)?),
        client_data_json: b64url(&cdj),
        authenticator_data: b64url(&ad),
        signature: b64url(sig.to_der().as_bytes()),
        user_handle: if pk.user_handle.is_empty() { String::new() } else { b64url(&b64_any(&pk.user_handle)?) },
    })
}

/// Creates a new passkey (`navigator.credentials.create`) for `origin`. Returns the
/// credential to store in the vault and the attestation ("none") for the page.
pub fn create(origin: &str, rp_id: &str, user_handle_b64: &str, user_name: &str, challenge_b64: &str) -> Result<(Passkey, Attestation)> {
    let rp_id = rp_id.trim().to_ascii_lowercase();
    if !rp_id_allowed(origin, &rp_id) {
        return Err(Error::InvalidParams("rpId does not match the page".into()));
    }
    let sk = loop {
        let bytes: Zeroizing<[u8; 32]> = Zeroizing::new(crypto::random_array()?);
        if let Ok(k) = SigningKey::from_slice(&bytes[..]) {
            break k;
        }
    };
    let point = public_point(&sk);
    let scalar = Zeroizing::new(sk.to_bytes().to_vec());
    let cred_id: [u8; 16] = crypto::random_array()?;

    let mut attested = AAGUID.to_vec();
    attested.extend_from_slice(&(cred_id.len() as u16).to_be_bytes());
    attested.extend_from_slice(&cred_id);
    attested.extend_from_slice(&cose_key(&point));
    let ad = auth_data(&rp_id, FLAG_UP | FLAG_UV | FLAG_BE | FLAG_BS | FLAG_AT, Some(&attested));
    let mut att = Vec::new();
    cbor(&mut att, &Cbor::Map(vec![
        (Cbor::Text("fmt"), Cbor::Text("none")),
        (Cbor::Text("attStmt"), Cbor::Map(vec![])),
        (Cbor::Text("authData"), Cbor::Bytes(&ad)),
    ]));
    let cdj = client_data("webauthn.create", challenge_b64, origin)?;

    let passkey = Passkey {
        rp_id: rp_id.clone(),
        credential_id: b64url(&cred_id),
        user_handle: b64url(&b64_any(user_handle_b64)?),
        user_name: Some(user_name.to_string()).filter(|s| !s.is_empty()),
        private_key: data_encoding::BASE64URL_NOPAD.encode(&pkcs8_der(&scalar, &point)),
        key_format: "pkcs8".into(),
        created_at: Some(now_unix()),
        counter: Some(0),
    };
    Ok((passkey, Attestation {
        credential_id: b64url(&cred_id),
        client_data_json: b64url(&cdj),
        attestation_object: b64url(&att),
        authenticator_data: b64url(&ad),
        public_key: b64url(&spki_der(&point)),
        public_key_algorithm: ES256,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use p256::ecdsa::signature::Verifier;

    #[test]
    fn rp_id_rules() {
        assert!(rp_id_allowed("https://github.com", "github.com"));
        assert!(rp_id_allowed("https://login.example.co.uk/", "example.co.uk"));
        assert!(rp_id_allowed("https://a.b.example.com:8443", "example.com"));
        assert!(rp_id_allowed("http://localhost:3000", "localhost"));
        assert!(!rp_id_allowed("https://example.co.uk", "co.uk"));
        assert!(!rp_id_allowed("https://evil.com", "github.com"));
        assert!(!rp_id_allowed("https://notgithub.com", "github.com"));
        assert!(!rp_id_allowed("http://github.com", "github.com"));
        assert!(!rp_id_allowed("https://user.github.io", "github.io"));
    }

    #[test]
    fn create_then_assert_verifies() {
        let (pk, att) = create("https://www.example.com", "example.com", "dXNlcg", "alice", "Y2hhbGxlbmdl").unwrap();
        assert_eq!(att.public_key_algorithm, ES256);
        // The stored key is PKCS#8 and signs; the signature verifies with the SPKI key.
        let a = assert(&pk, "https://example.com", "bm9uY2U").unwrap();
        let ad = b64_any(&a.authenticator_data).unwrap();
        assert_eq!(&ad[..32], Sha256::digest(b"example.com").as_slice());
        assert_eq!(ad[32] & (FLAG_UP | FLAG_UV), FLAG_UP | FLAG_UV);
        let cdj = b64_any(&a.client_data_json).unwrap();
        let v: serde_json::Value = serde_json::from_slice(&cdj).unwrap();
        assert_eq!((v["type"].as_str(), v["origin"].as_str(), v["challenge"].as_str()), (Some("webauthn.get"), Some("https://example.com"), Some("bm9uY2U")));
        let spki = b64_any(&att.public_key).unwrap();
        let vk = VerifyingKey::from_sec1_bytes(&spki[26..]).unwrap();
        let mut msg = ad.clone();
        msg.extend_from_slice(&Sha256::digest(&cdj));
        let sig = Signature::from_der(&b64_any(&a.signature).unwrap()).unwrap();
        vk.verify(&msg, &sig).unwrap();
        assert_eq!(a.user_handle, "dXNlcg");
        // Another site can't use it.
        assert!(assert(&pk, "https://evil.example.net", "bm9uY2U").is_err());
    }

    #[test]
    fn attestation_object_shape() {
        let (_, att) = create("https://example.com", "example.com", "dQ", "", "AA").unwrap();
        let obj = b64_any(&att.attestation_object).unwrap();
        // map(3) "fmt" "none"
        assert_eq!(obj[0], 0xa3);
        assert_eq!(&obj[1..5], b"\x63fmt");
        let ad = b64_any(&att.authenticator_data).unwrap();
        assert_eq!(ad[32] & FLAG_AT, FLAG_AT);
        assert_eq!(&ad[37..53], &AAGUID);
        assert_eq!(u16::from_be_bytes([ad[53], ad[54]]), 16);
    }

    #[test]
    fn imported_formats_sign() {
        let (pk, _) = create("https://example.com", "example.com", "dQ", "", "AA").unwrap();
        // Bitwarden / generic: base64 (std alphabet) PKCS#8.
        let der = b64_any(&pk.private_key).unwrap();
        let with = |key: String| {
            let mut p = pk.clone();
            p.private_key = key;
            p
        };
        let std = with(data_encoding::BASE64.encode(&der));
        assert!(assert(&std, "https://example.com", "AA").is_ok());
        // JWK with only d.
        let d = b64url(pkcs8_scalar(&der).unwrap());
        let jwk = with(format!(r#"{{"kty":"EC","crv":"P-256","d":"{d}"}}"#));
        assert!(assert(&jwk, "https://example.com", "AA").is_ok());
        let p384 = with(format!(r#"{{"kty":"EC","crv":"P-384","d":"{d}"}}"#));
        assert!(assert(&p384, "https://example.com", "AA").is_err());
    }
}
