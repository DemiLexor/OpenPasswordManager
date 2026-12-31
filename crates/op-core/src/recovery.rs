//! Recovery code: a second way to unwrap the Account Key when the master password
//! or the Secret Key are lost. No server or e-mail is involved.
//!
//! ```text
//! code          = 160 random bits, shown once as OPR-XXXX-XXXX-… (base32)
//! recovery_key  = HKDF-SHA256(salt, code, "openpassword/v1/recovery")
//! wrapped       = XChaCha20-Poly1305(recovery_key, AAD "op/v1/recovery|<account>", Account Key)
//! mac           = HMAC(Account-Key sub-key, salt || wrapped)
//! ```
//!
//! The code has 160 bits of entropy, so no slow KDF is needed: it can't be guessed
//! offline. The wrap travels in the account header so every synced device can be
//! recovered with the same code. Using the code consumes it: the account gets a new
//! master password, a new Secret Key and a new recovery code. Rotating the keys
//! (device revocation) removes it, because it wraps the old Account Key.

use data_encoding::BASE32_NOPAD;
use hmac::{KeyInit, Mac};
use serde::{Deserialize, Serialize};
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

use crate::crypto::{self, KdfParams, Key, SALT_LEN};
use crate::error::{Error, Result};
use crate::store::{MIN_MASTER_PASSWORD_LEN, Session, VaultFile, aad_account_key, get_meta, set_meta};
use crate::SecretKey;

const PREFIX: &str = "OPR";
const LEN: usize = 20;
const META: &str = "recovery";

/// A recovery code. Shown to the user once; never stored.
#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct RecoveryCode([u8; LEN]);

impl RecoveryCode {
    fn generate() -> Result<Self> {
        Ok(RecoveryCode(crypto::random_array()?))
    }

    /// `OPR-XXXX-XXXX-XXXX-XXXX-XXXX-XXXX-XXXX-XXXX`
    pub fn display(&self) -> Zeroizing<String> {
        let enc = Zeroizing::new(BASE32_NOPAD.encode(&self.0));
        let groups: Vec<&str> = (0..8).map(|i| &enc[i * 4..i * 4 + 4]).collect();
        Zeroizing::new(format!("{PREFIX}-{}", groups.join("-")))
    }

    /// Tolerant of case, spaces and dashes.
    pub fn parse(input: &str) -> Result<Self> {
        let cleaned = Zeroizing::new(
            input.chars().filter(|c| !c.is_whitespace() && *c != '-').collect::<String>().to_ascii_uppercase(),
        );
        let body = cleaned.strip_prefix(PREFIX).ok_or(Error::InvalidCredentials)?;
        let bytes = Zeroizing::new(BASE32_NOPAD.decode(body.as_bytes()).map_err(|_| Error::InvalidCredentials)?);
        Ok(RecoveryCode(bytes.as_slice().try_into().map_err(|_| Error::InvalidCredentials)?))
    }

    fn key(&self, salt: &[u8]) -> Result<Key> {
        let hk = hkdf::Hkdf::<sha2::Sha256>::new(Some(salt), &self.0);
        let mut out = Zeroizing::new([0u8; 32]);
        hk.expand(b"openpassword/v1/recovery", &mut *out).map_err(|_| Error::Integrity)?;
        Ok(Key::from_bytes(*out))
    }
}

impl std::fmt::Debug for RecoveryCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("RecoveryCode(<redacted>)")
    }
}

/// The wrapped Account Key as stored in the vault file and the account header.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RecoveryWrap {
    #[serde(with = "crate::sync::b64")]
    pub salt: Vec<u8>,
    #[serde(with = "crate::sync::b64")]
    pub wrapped: Vec<u8>,
    #[serde(with = "crate::sync::b64")]
    pub mac: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum RecoveryStatus {
    None,
    Active,
    /// Present but not made with this account's key (edited outside the app).
    Damaged,
}

fn aad(account: &uuid::Uuid) -> Vec<u8> {
    format!("op/v1/recovery|{account}").into_bytes()
}

pub(crate) fn load(conn: &rusqlite::Connection) -> Result<Option<RecoveryWrap>> {
    match get_meta(conn, META) {
        Ok(b) => Ok(Some(serde_json::from_slice(&b)?)),
        Err(Error::NotFound(_)) => Ok(None),
        Err(e) => Err(e),
    }
}

pub(crate) fn store(conn: &rusqlite::Connection, wrap: Option<&RecoveryWrap>) -> Result<()> {
    match wrap {
        Some(w) => set_meta(conn, META, &serde_json::to_vec(w)?),
        None => {
            conn.execute("DELETE FROM meta WHERE key = ?1", [META])?;
            Ok(())
        }
    }
}

fn mac(account_key: &Key, salt: &[u8], wrapped: &[u8]) -> Result<Vec<u8>> {
    let k = crypto::derive_subkey(account_key, "op/v1/recovery-mac")?;
    let mut m = <hmac::Hmac<sha2::Sha256> as KeyInit>::new_from_slice(k.as_bytes()).map_err(|_| Error::Integrity)?;
    m.update(salt);
    m.update(wrapped);
    Ok(m.finalize().into_bytes().to_vec())
}

fn new_wrap(account: &uuid::Uuid, account_key: &Key) -> Result<(RecoveryCode, RecoveryWrap)> {
    let code = RecoveryCode::generate()?;
    let salt: [u8; SALT_LEN] = crypto::random_array()?;
    let wrapped = crypto::seal(&code.key(&salt)?, &aad(account), account_key.as_bytes())?;
    let mac = mac(account_key, &salt, &wrapped)?;
    Ok((code, RecoveryWrap { salt: salt.to_vec(), wrapped, mac }))
}

impl Session {
    pub fn recovery_status(&self) -> Result<RecoveryStatus> {
        Ok(match load(self.conn())? {
            None => RecoveryStatus::None,
            Some(w) if crypto::ct_eq(&w.mac, &mac(&self.account_key, &w.salt, &w.wrapped)?) => RecoveryStatus::Active,
            Some(_) => RecoveryStatus::Damaged,
        })
    }

    /// Creates (or replaces) the recovery code. Requires the current credentials.
    /// The returned code must be shown to the user once.
    pub fn create_recovery_code(&mut self, password: &str, secret_key: &SecretKey) -> Result<RecoveryCode> {
        self.verify_credentials(password, secret_key)?;
        let (code, wrap) = new_wrap(&self.file.account_id, &self.account_key)?;
        self.write_header_change(Some(&wrap))?;
        Ok(code)
    }

    /// Removes the recovery code on every synced device.
    pub fn remove_recovery_code(&mut self, password: &str, secret_key: &SecretKey) -> Result<()> {
        self.verify_credentials(password, secret_key)?;
        self.write_header_change(None)
    }

    fn write_header_change(&mut self, wrap: Option<&RecoveryWrap>) -> Result<()> {
        let tx = self.conn().unchecked_transaction()?;
        store(&tx, wrap)?;
        let hv = self.next_version()?;
        set_meta(&tx, "header_version", &hv.to_le_bytes())?;
        tx.commit()?;
        Ok(())
    }
}

/// Result of [`VaultFile::recover`]: the unlocked session plus the new credentials
/// the user must save (new Emergency Kit and new recovery code).
pub struct Recovered {
    pub session: Session,
    pub secret_key: SecretKey,
    pub recovery_code: RecoveryCode,
}

impl VaultFile {
    pub fn has_recovery_code(&self) -> bool {
        matches!(load(&self.conn), Ok(Some(_)))
    }

    /// Unlocks with the recovery code and sets a new master password. A new Secret Key
    /// and a new recovery code are generated (the used code stops working). Other
    /// devices adopt the new credentials through sync.
    pub fn recover(self, code: &str, new_password: &str) -> Result<Recovered> {
        if new_password.chars().count() < MIN_MASTER_PASSWORD_LEN {
            return Err(Error::InvalidParams("master password is too short".into()));
        }
        let code = RecoveryCode::parse(code)?;
        let wrap = load(&self.conn)?.ok_or(Error::InvalidCredentials)?;
        let raw = crypto::open(&code.key(&wrap.salt)?, &aad(&self.account_id), &wrap.wrapped)
            .map_err(|_| Error::InvalidCredentials)?;
        let account_key = Key::from_slice(&raw)?;
        // The MAC proves the wrap was made by this account (not planted with a known AK).
        if !crypto::ct_eq(&wrap.mac, &mac(&account_key, &wrap.salt, &wrap.wrapped)?) {
            return Err(Error::Integrity);
        }

        let account = self.account_id;
        let secret_key = SecretKey::generate()?;
        let salt: [u8; SALT_LEN] = crypto::random_array()?;
        let kdf = KdfParams::DEFAULT.max_with(self.kdf);
        let kek = crypto::derive_kek(new_password, secret_key.as_bytes(), &salt, kdf)?;
        let wrapped_ak = crypto::seal(&kek, &aad_account_key(&account), account_key.as_bytes())?;
        let (recovery_code, new) = new_wrap(&account, &account_key)?;

        let mut session = Session::from_parts(self, account_key)?;
        let tx = session.conn().unchecked_transaction()?;
        set_meta(&tx, "salt", &salt)?;
        set_meta(&tx, "kdf", &serde_json::to_vec(&kdf)?)?;
        set_meta(&tx, "wrapped_account_key", &wrapped_ak)?;
        store(&tx, Some(&new))?;
        let hv = session.next_version()?;
        set_meta(&tx, "header_version", &hv.to_le_bytes())?;
        tx.commit()?;
        session.file.salt = salt;
        session.file.kdf = kdf;
        Ok(Recovered { session, secret_key, recovery_code })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_format_roundtrip() {
        let c = RecoveryCode::generate().unwrap();
        let s = c.display();
        assert!(s.starts_with("OPR-"));
        assert_eq!(s.len(), 3 + 8 * 5);
        assert_eq!(RecoveryCode::parse(&s.to_lowercase().replace('-', " ")).unwrap().0, c.0);
        assert!(RecoveryCode::parse("OPR-AAAA").is_err());
        assert!(RecoveryCode::parse(&s.replacen("OPR", "OP1", 1)).is_err());
    }
}
