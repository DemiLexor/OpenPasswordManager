//! SSH keys stored in the vault: parsing, generating and the SSH agent protocol
//! (draft-miller-ssh-agent) so `ssh`, `git` and friends can use them without the
//! private key ever being written to disk.
//!
//! The transport (Windows named pipe `openssh-ssh-agent`) and the user's approval
//! live in the desktop app; this module only speaks the protocol. Only
//! `REQUEST_IDENTITIES` and `SIGN_REQUEST` are supported: adding, removing or locking
//! keys through the agent is refused (keys are managed in the vault).

use ssh_key::encoding::Encode;
use ssh_key::private::{Ed25519Keypair, KeypairData};
use ssh_key::{HashAlg, LineEnding, PrivateKey, Signature};
use signature::Signer;
use zeroize::Zeroizing;

use crate::crypto;
use crate::error::{Error, Result};
use crate::model::{Category, FieldKind, ItemData};

const SSH_AGENT_FAILURE: u8 = 5;
const SSH_AGENTC_REQUEST_IDENTITIES: u8 = 11;
const SSH_AGENT_IDENTITIES_ANSWER: u8 = 12;
const SSH_AGENTC_SIGN_REQUEST: u8 = 13;
const SSH_AGENT_SIGN_RESPONSE: u8 = 14;
const SSH_AGENT_RSA_SHA2_256: u32 = 2;
const SSH_AGENT_RSA_SHA2_512: u32 = 4;
/// Largest agent message accepted (OpenSSH uses 256 KiB).
pub const MAX_MESSAGE: usize = 256 * 1024;

/// The OpenSSH private key text of an SSH key item (`-----BEGIN … PRIVATE KEY-----`).
pub fn private_key_text(d: &ItemData) -> Option<&str> {
    let looks = |v: &str| v.contains("-----BEGIN") && v.contains("PRIVATE KEY-----");
    d.fields
        .iter()
        .filter(|f| matches!(f.kind, FieldKind::Concealed | FieldKind::Password | FieldKind::MultilineText | FieldKind::Text))
        .map(|f| f.value.as_str())
        .find(|v| looks(v))
        .or_else(|| d.notes.as_deref().filter(|v| looks(v)))
}

/// Parses (and, with the item's password as passphrase, decrypts) an SSH key item.
pub fn parse_item(d: &ItemData) -> Result<PrivateKey> {
    let text = private_key_text(d).ok_or_else(|| Error::InvalidParams("no private key".into()))?;
    let key = PrivateKey::from_openssh(text.trim()).map_err(|_| Error::InvalidParams("unsupported private key".into()))?;
    if key.is_encrypted() {
        let pass = d.password.as_deref().filter(|p| !p.is_empty()).ok_or_else(|| Error::InvalidParams("encrypted key without passphrase".into()))?;
        return key.decrypt(pass).map_err(|_| Error::InvalidCredentials);
    }
    Ok(key)
}

/// `ssh-ed25519 AAAA… comment` and `SHA256:…` of a key.
pub fn public_line(key: &PrivateKey) -> Result<(String, String)> {
    let line = key.public_key().to_openssh().map_err(|_| Error::Integrity)?;
    Ok((line, key.fingerprint(HashAlg::Sha256).to_string()))
}

/// A new Ed25519 key as an SSH key item.
pub fn generate_item(title: &str, comment: &str) -> Result<ItemData> {
    let seed: Zeroizing<[u8; 32]> = Zeroizing::new(crypto::random_array()?);
    let pair = Ed25519Keypair::from_seed(&seed);
    let key = PrivateKey::new(KeypairData::Ed25519(pair), comment).map_err(|_| Error::Integrity)?;
    let private = key.to_openssh(LineEnding::LF).map_err(|_| Error::Integrity)?;
    let (public, fingerprint) = public_line(&key)?;
    let field = |label: &str, kind, value: &str| crate::model::Field { id: uuid::Uuid::new_v4(), label: label.into(), kind, value: value.into() };
    let mut d = ItemData::default();
    d.title = title.into();
    d.category = Category::SshKey;
    d.fields = vec![
        field("Private key", FieldKind::Concealed, &private),
        field("Public key", FieldKind::MultilineText, &public),
        field("Fingerprint", FieldKind::Text, &fingerprint),
        field("Key type", FieldKind::Text, "ed25519"),
    ];
    Ok(d)
}

/// A key offered by the agent.
pub struct AgentKey {
    pub item: uuid::Uuid,
    pub title: String,
    pub key: PrivateKey,
}

impl AgentKey {
    fn blob(&self) -> Vec<u8> {
        {
            let mut v = Vec::new();
            let _ = self.key.public_key().key_data().encode(&mut v);
            v
        }
    }
}

/// What the agent was asked to do (for the approval prompt and the log).
pub enum Request<'a> {
    List,
    Sign { key: &'a AgentKey },
    Other,
}

/// Reads the key blob a sign request refers to without answering it.
pub fn classify<'a>(body: &[u8], keys: &'a [AgentKey]) -> Request<'a> {
    match body.first() {
        Some(&SSH_AGENTC_REQUEST_IDENTITIES) => Request::List,
        Some(&SSH_AGENTC_SIGN_REQUEST) => {
            let mut r = Reader(&body[1..]);
            match r.string() {
                Some(blob) => keys.iter().find(|k| k.blob() == blob).map_or(Request::Other, |key| Request::Sign { key }),
                None => Request::Other,
            }
        }
        _ => Request::Other,
    }
}

/// Answers one agent message (without its length prefix). `approved` says whether the
/// user allowed the signature (only asked for sign requests of a known key).
pub fn respond(body: &[u8], keys: &[AgentKey], approved: bool) -> Vec<u8> {
    let fail = vec![SSH_AGENT_FAILURE];
    match body.first() {
        Some(&SSH_AGENTC_REQUEST_IDENTITIES) => {
            let mut out = vec![SSH_AGENT_IDENTITIES_ANSWER];
            out.extend_from_slice(&(keys.len() as u32).to_be_bytes());
            for k in keys {
                put_string(&mut out, &k.blob());
                put_string(&mut out, k.title.as_bytes());
            }
            out
        }
        Some(&SSH_AGENTC_SIGN_REQUEST) => {
            let mut r = Reader(&body[1..]);
            let (Some(blob), Some(data), Some(flags)) = (r.string(), r.string(), r.u32()) else { return fail };
            let Some(k) = keys.iter().find(|k| k.blob() == blob) else { return fail };
            if !approved {
                return fail;
            }
            let sig: Option<Signature> = match k.key.key_data() {
                KeypairData::Rsa(rsa) => {
                    let hash = if flags & SSH_AGENT_RSA_SHA2_512 != 0 {
                        Some(HashAlg::Sha512)
                    } else if flags & SSH_AGENT_RSA_SHA2_256 != 0 {
                        Some(HashAlg::Sha256)
                    } else {
                        // Legacy ssh-rsa (SHA-1) signatures are refused.
                        return fail;
                    };
                    (rsa, hash).try_sign(data).ok()
                }
                other => other.try_sign(data).ok(),
            };
            let Some(sig) = sig else { return fail };
            let mut enc = Vec::new();
            if sig.encode(&mut enc).is_err() {
                return fail;
            }
            let mut out = vec![SSH_AGENT_SIGN_RESPONSE];
            put_string(&mut out, &enc);
            out
        }
        _ => fail,
    }
}

fn put_string(out: &mut Vec<u8>, b: &[u8]) {
    out.extend_from_slice(&(b.len() as u32).to_be_bytes());
    out.extend_from_slice(b);
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn u32(&mut self) -> Option<u32> {
        let (h, t) = self.0.split_at_checked(4)?;
        self.0 = t;
        Some(u32::from_be_bytes(h.try_into().ok()?))
    }
    fn string(&mut self) -> Option<&'a [u8]> {
        let n = self.u32()? as usize;
        let (h, t) = self.0.split_at_checked(n)?;
        self.0 = t;
        Some(h)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use signature::Verifier;

    fn agent_key() -> AgentKey {
        let d = generate_item("Server", "me@pc").unwrap();
        AgentKey { item: uuid::Uuid::new_v4(), title: "Server".into(), key: parse_item(&d).unwrap() }
    }

    #[test]
    fn generated_item_parses_and_has_public_line() {
        let d = generate_item("Server", "me@pc").unwrap();
        let key = parse_item(&d).unwrap();
        let (line, fp) = public_line(&key).unwrap();
        assert!(line.starts_with("ssh-ed25519 ") && line.ends_with("me@pc"));
        assert!(fp.starts_with("SHA256:"));
        assert!(d.fields.iter().any(|f| f.value == line));
    }

    #[test]
    fn lists_and_signs_only_when_approved() {
        let keys = vec![agent_key()];
        let list = respond(&[SSH_AGENTC_REQUEST_IDENTITIES], &keys, false);
        assert_eq!(list[0], SSH_AGENT_IDENTITIES_ANSWER);
        assert_eq!(u32::from_be_bytes(list[1..5].try_into().unwrap()), 1);

        let mut req = vec![SSH_AGENTC_SIGN_REQUEST];
        put_string(&mut req, &keys[0].blob());
        put_string(&mut req, b"session data");
        req.extend_from_slice(&0u32.to_be_bytes());
        assert!(matches!(classify(&req, &keys), Request::Sign { .. }));
        assert_eq!(respond(&req, &keys, false), vec![SSH_AGENT_FAILURE]);

        let resp = respond(&req, &keys, true);
        assert_eq!(resp[0], SSH_AGENT_SIGN_RESPONSE);
        let mut r = Reader(&resp[1..]);
        let enc = r.string().unwrap();
        let sig = Signature::try_from(enc).unwrap();
        keys[0].key.public_key().key_data().verify(b"session data", &sig).unwrap();
    }

    #[test]
    fn unknown_keys_and_messages_fail() {
        let keys = vec![agent_key()];
        let other = agent_key();
        let mut req = vec![SSH_AGENTC_SIGN_REQUEST];
        put_string(&mut req, &other.blob());
        put_string(&mut req, b"x");
        req.extend_from_slice(&0u32.to_be_bytes());
        assert!(matches!(classify(&req, &keys), Request::Other));
        assert_eq!(respond(&req, &keys, true), vec![SSH_AGENT_FAILURE]);
        // ADD_IDENTITY (17), REMOVE_ALL (19), truncated input.
        assert_eq!(respond(&[17, 0, 0], &keys, true), vec![SSH_AGENT_FAILURE]);
        assert_eq!(respond(&[19], &keys, true), vec![SSH_AGENT_FAILURE]);
        assert_eq!(respond(&[SSH_AGENTC_SIGN_REQUEST, 0, 0, 9], &keys, true), vec![SSH_AGENT_FAILURE]);
        assert_eq!(respond(&[], &keys, true), vec![SSH_AGENT_FAILURE]);
    }
}
