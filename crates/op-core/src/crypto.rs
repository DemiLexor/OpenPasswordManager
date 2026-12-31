//! Low-level cryptographic primitives.
//!
//! * KDF: Argon2id (memory-hard) over the NFKC-normalized master password,
//!   combined with the 128-bit Secret Key through HKDF-SHA256 ("two-secret key derivation").
//! * AEAD: XChaCha20-Poly1305 with random 192-bit nonces and mandatory associated data
//!   that binds every ciphertext to its context (record type + ids), so blobs cannot be
//!   swapped between rows or vaults without detection.
//!
//! Every key lives in a [`Key`] which is zeroized on drop.

use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::{
    XChaCha20Poly1305, XNonce,
    aead::{Aead, KeyInit, Payload},
};
use hkdf::Hkdf;
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use unicode_normalization::UnicodeNormalization;
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

use crate::error::{Error, Result};

pub const KEY_LEN: usize = 32;
pub const SALT_LEN: usize = 32;
const NONCE_LEN: usize = 24;
/// Envelope format version, first byte of every sealed blob.
const ENVELOPE_V1: u8 = 1;

/// A 256-bit symmetric key, wiped from memory when dropped.
#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct Key([u8; KEY_LEN]);

impl Key {
    pub fn generate() -> Result<Self> {
        let mut k = [0u8; KEY_LEN];
        fill_random(&mut k)?;
        Ok(Key(k))
    }

    pub fn from_bytes(bytes: [u8; KEY_LEN]) -> Self {
        Key(bytes)
    }

    pub fn from_slice(bytes: &[u8]) -> Result<Self> {
        let arr: [u8; KEY_LEN] = bytes.try_into().map_err(|_| Error::Integrity)?;
        Ok(Key(arr))
    }

    pub fn as_bytes(&self) -> &[u8; KEY_LEN] {
        &self.0
    }
}

impl std::fmt::Debug for Key {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Key(<redacted>)")
    }
}

pub fn fill_random(buf: &mut [u8]) -> Result<()> {
    getrandom::fill(buf).map_err(|_| Error::Rng)
}

pub fn random_array<const N: usize>() -> Result<[u8; N]> {
    let mut a = [0u8; N];
    fill_random(&mut a)?;
    Ok(a)
}

/// Argon2id cost parameters. Stored (unencrypted) alongside the vault so they can be
/// raised over time without breaking existing vaults.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct KdfParams {
    /// Memory in KiB.
    pub m_cost: u32,
    /// Iterations.
    pub t_cost: u32,
    /// Lanes.
    pub p_cost: u32,
}

impl KdfParams {
    /// Default for desktops and modern phones: 256 MiB, 3 passes, 4 lanes.
    /// Roughly 0.5–1 s on a current laptop.
    pub const DEFAULT: KdfParams = KdfParams { m_cost: 256 * 1024, t_cost: 3, p_cost: 4 };

    /// Minimum accepted when opening a vault, so a tampered header cannot
    /// silently downgrade the KDF to something trivially brute-forceable.
    pub const MINIMUM: KdfParams = KdfParams { m_cost: 64 * 1024, t_cost: 2, p_cost: 1 };

    /// Very cheap parameters for unit tests only.
    #[cfg(test)]
    pub const INSECURE_TEST: KdfParams = KdfParams { m_cost: 64 * 1024, t_cost: 2, p_cost: 1 };

    pub fn validate(&self) -> Result<()> {
        if self.m_cost < Self::MINIMUM.m_cost
            || self.t_cost < Self::MINIMUM.t_cost
            || self.p_cost < Self::MINIMUM.p_cost
        {
            return Err(Error::InvalidParams("KDF parameters below security minimum".into()));
        }
        // Upper bounds stop a tampered header from exhausting RAM/CPU at unlock (DoS).
        if self.m_cost > 1024 * 1024 || self.t_cost > 16 || self.p_cost > 16 {
            return Err(Error::InvalidParams("KDF parameters unreasonably large".into()));
        }
        Ok(())
    }
}

/// Normalizes the master password so the same visual password typed on Windows,
/// macOS, Android or iOS always yields the same bytes.
pub fn normalize_password(password: &str) -> Zeroizing<String> {
    Zeroizing::new(password.nfkc().collect())
}

/// Derives the Key Encryption Key (KEK) from master password + Secret Key.
///
/// ```text
/// pw_key = Argon2id(NFKC(password), salt, params)
/// sk_key = HKDF-SHA256(salt = salt, ikm = secret_key, info = "openpassword/v1/secret-key")
/// kek    = HKDF-SHA256(salt = salt, ikm = pw_key || sk_key, info = "openpassword/v1/kek")
/// ```
///
/// An attacker holding only the vault file needs *both* secrets; the 128-bit Secret Key
/// makes offline brute force of weak master passwords infeasible.
pub fn derive_kek(password: &str, secret_key: &[u8], salt: &[u8], params: KdfParams) -> Result<Key> {
    params.validate()?;
    let pwd = normalize_password(password);

    let argon_params = Params::new(params.m_cost, params.t_cost, params.p_cost, Some(KEY_LEN))
        .map_err(|e| Error::InvalidParams(e.to_string()))?;
    let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, argon_params);

    let mut ikm = Zeroizing::new([0u8; KEY_LEN * 2]);
    argon
        .hash_password_into(pwd.as_bytes(), salt, &mut ikm[..KEY_LEN])
        .map_err(|e| Error::InvalidParams(e.to_string()))?;

    Hkdf::<Sha256>::new(Some(salt), secret_key)
        .expand(b"openpassword/v1/secret-key", &mut ikm[KEY_LEN..])
        .map_err(|_| Error::InvalidParams("hkdf".into()))?;

    let mut kek = [0u8; KEY_LEN];
    Hkdf::<Sha256>::new(Some(salt), &ikm[..])
        .expand(b"openpassword/v1/kek", &mut kek)
        .map_err(|_| Error::InvalidParams("hkdf".into()))?;
    Ok(Key(kek))
}

/// Derives a purpose-specific sub-key (e.g. for sync authentication) from a root key.
pub fn derive_subkey(root: &Key, info: &str) -> Result<Key> {
    let mut out = [0u8; KEY_LEN];
    Hkdf::<Sha256>::new(None, root.as_bytes())
        .expand(info.as_bytes(), &mut out)
        .map_err(|_| Error::InvalidParams("hkdf".into()))?;
    Ok(Key(out))
}

/// Encrypts `plaintext`. Output layout: `version(1) || nonce(24) || ciphertext || tag(16)`.
pub fn seal(key: &Key, aad: &[u8], plaintext: &[u8]) -> Result<Vec<u8>> {
    let cipher = XChaCha20Poly1305::new_from_slice(key.as_bytes()).map_err(|_| Error::Integrity)?;
    let nonce_bytes: [u8; NONCE_LEN] = random_array()?;
    let nonce = XNonce::from(nonce_bytes);
    let full_aad = envelope_aad(aad);
    let ct = cipher
        .encrypt(&nonce, Payload { msg: plaintext, aad: &full_aad })
        .map_err(|_| Error::Integrity)?;

    let mut out = Vec::with_capacity(1 + NONCE_LEN + ct.len());
    out.push(ENVELOPE_V1);
    out.extend_from_slice(&nonce_bytes);
    out.extend_from_slice(&ct);
    Ok(out)
}

/// Decrypts a blob produced by [`seal`]. The returned buffer is zeroized on drop.
pub fn open(key: &Key, aad: &[u8], blob: &[u8]) -> Result<Zeroizing<Vec<u8>>> {
    if blob.len() < 1 + NONCE_LEN + 16 || blob[0] != ENVELOPE_V1 {
        return Err(Error::Integrity);
    }
    let cipher = XChaCha20Poly1305::new_from_slice(key.as_bytes()).map_err(|_| Error::Integrity)?;
    let nonce = XNonce::try_from(&blob[1..1 + NONCE_LEN]).map_err(|_| Error::Integrity)?;
    let full_aad = envelope_aad(aad);
    let pt = cipher
        .decrypt(&nonce, Payload { msg: &blob[1 + NONCE_LEN..], aad: &full_aad })
        .map_err(|_| Error::Integrity)?;
    Ok(Zeroizing::new(pt))
}

fn envelope_aad(aad: &[u8]) -> Vec<u8> {
    let mut v = Vec::with_capacity(aad.len() + 1);
    v.push(ENVELOPE_V1);
    v.extend_from_slice(aad);
    v
}

/// Constant-time equality for secrets.
pub fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seal_open_roundtrip() {
        let k = Key::generate().unwrap();
        let blob = seal(&k, b"item:1", b"hola mundo").unwrap();
        assert_eq!(&open(&k, b"item:1", &blob).unwrap()[..], b"hola mundo");
    }

    #[test]
    fn wrong_aad_or_key_fails() {
        let k = Key::generate().unwrap();
        let blob = seal(&k, b"item:1", b"secret").unwrap();
        assert!(matches!(open(&k, b"item:2", &blob), Err(Error::Integrity)));
        let k2 = Key::generate().unwrap();
        assert!(matches!(open(&k2, b"item:1", &blob), Err(Error::Integrity)));
    }

    #[test]
    fn tampering_detected() {
        let k = Key::generate().unwrap();
        let mut blob = seal(&k, b"", b"secret").unwrap();
        let last = blob.len() - 1;
        blob[last] ^= 1;
        assert!(open(&k, b"", &blob).is_err());
    }

    #[test]
    fn nonces_are_unique() {
        let k = Key::generate().unwrap();
        assert_ne!(seal(&k, b"", b"x").unwrap(), seal(&k, b"", b"x").unwrap());
    }

    #[test]
    fn kek_depends_on_both_secrets() {
        let salt = [7u8; SALT_LEN];
        let p = KdfParams::INSECURE_TEST;
        let a = derive_kek("pässword", b"sk-one", &salt, p).unwrap();
        let b = derive_kek("pässword", b"sk-one", &salt, p).unwrap();
        let c = derive_kek("pässword", b"sk-two", &salt, p).unwrap();
        let d = derive_kek("passw0rd", b"sk-one", &salt, p).unwrap();
        assert_eq!(a.as_bytes(), b.as_bytes());
        assert_ne!(a.as_bytes(), c.as_bytes());
        assert_ne!(a.as_bytes(), d.as_bytes());
    }

    #[test]
    fn unicode_normalization_is_stable() {
        // "é" precomposed vs. "e" + combining acute accent.
        let salt = [1u8; SALT_LEN];
        let p = KdfParams::INSECURE_TEST;
        let a = derive_kek("caf\u{e9}", b"sk", &salt, p).unwrap();
        let b = derive_kek("cafe\u{301}", b"sk", &salt, p).unwrap();
        assert_eq!(a.as_bytes(), b.as_bytes());
    }

    #[test]
    fn weak_kdf_params_rejected() {
        let weak = KdfParams { m_cost: 1024, t_cost: 1, p_cost: 1 };
        assert!(derive_kek("x", b"y", &[0u8; SALT_LEN], weak).is_err());
    }
}
