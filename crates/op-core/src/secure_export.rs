//! Encrypted export (`.opexport`): a portable copy of the vault that nobody can read
//! without the key, for moving data or keeping an offline copy.
//!
//! Two modes, like Bitwarden's encrypted exports:
//! * **Password-protected**: opens anywhere with a password chosen at export time.
//!   There is no Secret Key in this mode, so the password must be strong (enforced:
//!   at least 14 characters and ~75 bits of estimated entropy) and the KDF is heavier
//!   than the vault's (Argon2id, 256 MiB, 4 passes).
//! * **Account-restricted**: encrypted with a sub-key of the Account Key, so only this
//!   account (master password + Secret Key) can open it.
//!
//! File layout (everything before the ciphertext is authenticated as AAD, so the KDF
//! parameters, salt or mode can't be tampered with or downgraded):
//! ```text
//! "OPEXPORT" | version u8 | mode u8 | m_cost u32 | t_cost u32 | p_cost u32 |
//! salt [32] | account_id [16] | seal(key, aad = header, padded JSON)
//! ```
//! The JSON is padded to a multiple of 32 KiB so the file size reveals little about how
//! many items it holds. AEAD (XChaCha20-Poly1305) detects a wrong key or any modified
//! byte; there is no separate "key check" value to attack.

use argon2::{Algorithm, Argon2, Params, Version};
use hkdf::Hkdf;
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use uuid::Uuid;
use zeroize::{Zeroize, Zeroizing};

use crate::crypto::{self, KdfParams, Key};
use crate::error::{Error, Result};
use crate::import::{ImportReport, ImportedItem};
use crate::model::ItemData;
use crate::{Session, now_unix};

const MAGIC: &[u8; 8] = b"OPEXPORT";
const VERSION: u8 = 1;
const MODE_PASSWORD: u8 = 1;
const MODE_ACCOUNT: u8 = 2;
const SALT_LEN: usize = 32;
const HEADER_LEN: usize = 8 + 1 + 1 + 12 + SALT_LEN + 16;
const PAD_TO: usize = 32 * 1024;

/// Export KDF: heavier than the vault default because no Secret Key is involved.
pub const EXPORT_KDF: KdfParams = KdfParams { m_cost: 256 * 1024, t_cost: 4, p_cost: 4 };
pub const MIN_EXPORT_PASSWORD_LEN: usize = 14;
pub const MIN_EXPORT_PASSWORD_BITS: f64 = 75.0;

pub enum Protection<'a> {
    Password(&'a str),
    Account(&'a Session),
}

#[derive(Serialize, Deserialize)]
struct Payload {
    format: String,
    version: u32,
    created_at: i64,
    vaults: Vec<PayloadVault>,
    /// Contents of the attachments, by attachment id (absent in older exports).
    #[serde(default)]
    files: Vec<PayloadFile>,
}

#[derive(Serialize, Deserialize)]
struct PayloadFile {
    id: Uuid,
    #[serde(with = "b64")]
    data: Vec<u8>,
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

/// Largest encrypted export accepted for import (attachments make them big).
pub const MAX_EXPORT_BYTES: usize = 1024 * 1024 * 1024;

#[derive(Serialize, Deserialize)]
struct PayloadVault {
    name: String,
    items: Vec<ItemData>,
}

/// True if `bytes` start like an encrypted export.
pub fn is_encrypted_export(bytes: &[u8]) -> bool {
    bytes.starts_with(MAGIC)
}

/// Rejects export passwords that could be brute-forced offline.
pub fn check_export_password(password: &str) -> Result<()> {
    let len = password.chars().count();
    let distinct = password.chars().collect::<std::collections::HashSet<_>>().len();
    // The pool estimate alone rates "aaaaaaaaaaaaaaaaaaaa" as strong; cap it by the
    // characters actually used.
    let bits = crate::generator::estimate_entropy_bits(password).min(len as f64 * (distinct.max(1) as f64).log2());
    if len < MIN_EXPORT_PASSWORD_LEN || distinct < 8 || bits < MIN_EXPORT_PASSWORD_BITS {
        return Err(Error::InvalidParams("export password is too weak".into()));
    }
    Ok(())
}

fn password_key(password: &str, salt: &[u8], kdf: KdfParams) -> Result<Key> {
    kdf.validate()?;
    let pwd = crypto::normalize_password(password);
    let params = Params::new(kdf.m_cost, kdf.t_cost, kdf.p_cost, Some(32)).map_err(|e| Error::InvalidParams(e.to_string()))?;
    let mut ikm = Zeroizing::new([0u8; 32]);
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
        .hash_password_into(pwd.as_bytes(), salt, &mut ikm[..])
        .map_err(|e| Error::InvalidParams(e.to_string()))?;
    expand(&ikm[..], salt, b"openpassword/v1/export-password")
}

fn account_key(session: &Session, salt: &[u8]) -> Result<Key> {
    let root = crypto::derive_subkey(&session.account_key, "op/v1/export")?;
    expand(root.as_bytes(), salt, b"openpassword/v1/export-account")
}

fn expand(ikm: &[u8], salt: &[u8], info: &[u8]) -> Result<Key> {
    let mut out = [0u8; 32];
    Hkdf::<Sha256>::new(Some(salt), ikm).expand(info, &mut out).map_err(|_| Error::InvalidParams("hkdf".into()))?;
    Ok(Key::from_bytes(out))
}

fn header(mode: u8, kdf: KdfParams, salt: &[u8; SALT_LEN], account: Uuid) -> Vec<u8> {
    let mut h = Vec::with_capacity(HEADER_LEN);
    h.extend_from_slice(MAGIC);
    h.push(VERSION);
    h.push(mode);
    for v in [kdf.m_cost, kdf.t_cost, kdf.p_cost] {
        h.extend_from_slice(&v.to_le_bytes());
    }
    h.extend_from_slice(salt);
    h.extend_from_slice(account.as_bytes());
    h
}

/// Builds an encrypted export of `vaults` (`(vault name, items)`).
/// `files` holds the decrypted contents of the items' attachments (by attachment id).
pub fn seal_export<'a>(
    vaults: impl IntoIterator<Item = (&'a str, Vec<ItemData>)>,
    files: Vec<(Uuid, Zeroizing<Vec<u8>>)>,
    protection: Protection<'_>,
) -> Result<Vec<u8>> {
    let payload = Payload {
        format: "openpassword-export".into(),
        version: 1,
        created_at: now_unix(),
        // Attachment keys are meaningless elsewhere: the contents travel in `files`.
        vaults: vaults
            .into_iter()
            .map(|(name, mut items)| {
                for it in &mut items {
                    for a in &mut it.attachments {
                        a.key.zeroize();
                        a.key.clear();
                    }
                }
                PayloadVault { name: name.to_string(), items }
            })
            .collect(),
        files: files.into_iter().map(|(id, data)| PayloadFile { id, data: data.to_vec() }).collect(),
    };
    let mut json = Zeroizing::new(serde_json::to_vec(&payload)?);
    // Trailing whitespace is valid JSON: pad to hide the exact size.
    let padded = json.len().div_ceil(PAD_TO).max(1) * PAD_TO;
    json.resize(padded, b' ');

    let salt: [u8; SALT_LEN] = crypto::random_array()?;
    let (mode, kdf, account, key) = match protection {
        Protection::Password(pw) => {
            check_export_password(pw)?;
            (MODE_PASSWORD, EXPORT_KDF, Uuid::nil(), password_key(pw, &salt, EXPORT_KDF)?)
        }
        Protection::Account(s) => (MODE_ACCOUNT, KdfParams { m_cost: 0, t_cost: 0, p_cost: 0 }, s.account_id(), account_key(s, &salt)?),
    };
    let mut out = header(mode, kdf, &salt, account);
    let ct = crypto::seal(&key, &out, &json)?;
    out.extend_from_slice(&ct);
    Ok(out)
}

/// What an encrypted export needs to be opened.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportKind {
    Password,
    /// Account-restricted to this account id.
    Account(Uuid),
}

pub fn export_kind(bytes: &[u8]) -> Result<ExportKind> {
    let h = parse_header(bytes)?;
    Ok(if h.mode == MODE_PASSWORD { ExportKind::Password } else { ExportKind::Account(h.account) })
}

struct Header {
    mode: u8,
    kdf: KdfParams,
    salt: [u8; SALT_LEN],
    account: Uuid,
}

fn parse_header(b: &[u8]) -> Result<Header> {
    if b.len() < HEADER_LEN || !b.starts_with(MAGIC) {
        return Err(Error::InvalidParams("not an OpenPassword export".into()));
    }
    if b[8] != VERSION {
        return Err(Error::UnsupportedVersion(b[8] as u32));
    }
    let u = |i: usize| u32::from_le_bytes(b[i..i + 4].try_into().unwrap());
    let h = Header {
        mode: b[9],
        kdf: KdfParams { m_cost: u(10), t_cost: u(14), p_cost: u(18) },
        salt: b[22..22 + SALT_LEN].try_into().unwrap(),
        account: Uuid::from_slice(&b[22 + SALT_LEN..HEADER_LEN]).map_err(|_| Error::Integrity)?,
    };
    match h.mode {
        // Bounds-checked: a crafted file can't downgrade the KDF or exhaust memory.
        MODE_PASSWORD => h.kdf.validate()?,
        MODE_ACCOUNT => {}
        _ => return Err(Error::InvalidParams("unknown export mode".into())),
    }
    Ok(h)
}

/// Decrypts an encrypted export into an import report (vault name → folder).
/// A wrong password or account yields [`Error::InvalidCredentials`].
pub fn open_export(bytes: &[u8], protection: Protection<'_>) -> Result<ImportReport> {
    if bytes.len() > MAX_EXPORT_BYTES {
        return Err(Error::InvalidParams("file is too large".into()));
    }
    let h = parse_header(bytes)?;
    let key = match (h.mode, protection) {
        (MODE_PASSWORD, Protection::Password(pw)) => password_key(pw, &h.salt, h.kdf)?,
        (MODE_ACCOUNT, Protection::Account(s)) => {
            if s.account_id() != h.account {
                return Err(Error::InvalidCredentials);
            }
            account_key(s, &h.salt)?
        }
        _ => return Err(Error::InvalidCredentials),
    };
    let json = crypto::open(&key, &bytes[..HEADER_LEN], &bytes[HEADER_LEN..]).map_err(|_| Error::InvalidCredentials)?;
    let payload: Payload = serde_json::from_slice(&json)?;
    if payload.format != "openpassword-export" {
        return Err(Error::InvalidParams("not an OpenPassword export".into()));
    }
    let mut contents: std::collections::HashMap<Uuid, Vec<u8>> = payload.files.into_iter().map(|f| (f.id, f.data)).collect();
    let mut items = Vec::new();
    for v in payload.vaults {
        for mut data in v.items {
            // Attachments are re-created (with new keys) from their contents on import.
            let files = std::mem::take(&mut data.attachments)
                .iter()
                .filter_map(|a| Some(crate::import::ImportedFile { name: a.name.clone(), bytes: Zeroizing::new(contents.remove(&a.id)?) }))
                .collect();
            items.push(ImportedItem { data, folder: Some(v.name.clone()), files });
        }
    }
    for (_, mut d) in contents {
        d.zeroize();
    }
    Ok(ImportReport { format: "OpenPassword (cifrado)".into(), items, skipped: 0, warnings: Vec::new() })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::VaultFile;

    const STRONG: &str = "tortuga-Marte-cafe-violin-93";

    fn item(t: &str) -> ItemData {
        let mut d = ItemData::default();
        d.title = t.into();
        d.password = Some("hunter2-SuperSecret".into());
        d
    }

    #[test]
    fn password_roundtrip_and_wrong_password() {
        let file = seal_export([("Personal", vec![item("Banco"), item("Mail")])], Vec::new(), Protection::Password(STRONG)).unwrap();
        assert!(is_encrypted_export(&file));
        assert_eq!(export_kind(&file).unwrap(), ExportKind::Password);
        let raw = String::from_utf8_lossy(&file);
        assert!(!raw.contains("Banco") && !raw.contains("hunter2") && !raw.contains("Personal"));
        assert_eq!(file.len() % 1024, (HEADER_LEN + 1 + 24 + 16) % 1024, "payload is padded");

        let r = open_export(&file, Protection::Password(STRONG)).unwrap();
        assert_eq!(r.items.len(), 2);
        assert_eq!(r.items[0].folder.as_deref(), Some("Personal"));
        assert_eq!(r.items[1].data.password.as_deref(), Some("hunter2-SuperSecret"));
        assert!(matches!(open_export(&file, Protection::Password("tortuga-Marte-cafe-violin-94")), Err(Error::InvalidCredentials)));
    }

    #[test]
    fn weak_passwords_are_refused() {
        for pw in ["password", "Password123!", "aaaaaaaaaaaaaaaaaaaa"] {
            assert!(seal_export([("V", vec![item("x")])], Vec::new(), Protection::Password(pw)).is_err(), "{pw}");
        }
    }

    #[test]
    fn tampering_and_downgrade_are_detected() {
        let file = seal_export([("V", vec![item("x")])], Vec::new(), Protection::Password(STRONG)).unwrap();
        // Lower the KDF memory in the header: either refused or authentication fails.
        let mut f = file.clone();
        f[10..14].copy_from_slice(&(64u32 * 1024).to_le_bytes());
        assert!(open_export(&f, Protection::Password(STRONG)).is_err());
        let mut f = file.clone();
        f[10..14].copy_from_slice(&8u32.to_le_bytes());
        assert!(matches!(open_export(&f, Protection::Password(STRONG)), Err(Error::InvalidParams(_))));
        // Flip one ciphertext byte.
        let mut f = file;
        let n = f.len() - 5;
        f[n] ^= 1;
        assert!(open_export(&f, Protection::Password(STRONG)).is_err());
    }

    #[test]
    fn account_restricted() {
        let dir = tempfile::tempdir().unwrap();
        let pw = "correct horse battery staple";
        let (a, _) = VaultFile::create(dir.path().join("a.opvault"), pw, KdfParams::INSECURE_TEST).unwrap();
        let (b, _) = VaultFile::create(dir.path().join("b.opvault"), pw, KdfParams::INSECURE_TEST).unwrap();
        let file = seal_export([("V", vec![item("x")])], Vec::new(), Protection::Account(&a)).unwrap();
        assert_eq!(export_kind(&file).unwrap(), ExportKind::Account(a.account_id()));
        assert_eq!(open_export(&file, Protection::Account(&a)).unwrap().items.len(), 1);
        assert!(matches!(open_export(&file, Protection::Account(&b)), Err(Error::InvalidCredentials)));
        assert!(matches!(open_export(&file, Protection::Password(STRONG)), Err(Error::InvalidCredentials)));
    }
}
