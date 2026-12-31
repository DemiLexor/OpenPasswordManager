//! Primitives used by 1Password's account protocol ("Two-Secret Key Derivation",
//! AES-256-GCM JWK containers and RSA-OAEP keysets).

use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use data_encoding::{BASE64, BASE64_NOPAD, BASE64URL, BASE64URL_NOPAD};
use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256, Sha512};
use unicode_normalization::UnicodeNormalization;
use zeroize::Zeroizing;

use crate::Error;

pub(crate) fn sha256(data: &[u8]) -> [u8; 32] {
    Sha256::digest(data).into()
}

pub(crate) fn hmac_sha256(key: &[u8], data: &[u8]) -> [u8; 32] {
    let mut m = <Hmac<Sha256> as KeyInit>::new_from_slice(key).expect("any key length");
    m.update(data);
    m.finalize().into_bytes().into()
}

/// HKDF-SHA256 with `info = method name`, 32 bytes out.
pub(crate) fn hkdf(method: &str, ikm: &[u8], salt: &[u8]) -> Zeroizing<[u8; 32]> {
    let mut out = Zeroizing::new([0u8; 32]);
    hkdf::Hkdf::<Sha256>::new(Some(salt), ikm).expand(method.as_bytes(), out.as_mut()).expect("32 bytes is valid");
    out
}

/// 1Password normalises the password (trim + NFKD) before PBKDF2 for the `PBES2g-` methods.
pub(crate) fn normalize_password(password: &str) -> Zeroizing<String> {
    Zeroizing::new(password.trim().nfkd().collect())
}

pub(crate) fn normalize_username(username: &str) -> String {
    username.trim().to_lowercase()
}

/// `PBES2g-HS256` / `PBES2g-HS512` (PBKDF2), 32 bytes out.
pub(crate) fn pbes2(method: &str, password: &str, salt: &[u8], iterations: u32) -> Result<Zeroizing<[u8; 32]>, Error> {
    if iterations == 0 || iterations > 10_000_000 {
        return Err(Error::Protocol("invalid PBKDF2 iteration count"));
    }
    let mut out = Zeroizing::new([0u8; 32]);
    let pw = normalize_password(password);
    match method {
        "PBES2g-HS256" => pbkdf2::pbkdf2_hmac::<Sha256>(pw.as_bytes(), salt, iterations, out.as_mut()),
        "PBES2g-HS512" => pbkdf2::pbkdf2_hmac::<Sha512>(pw.as_bytes(), salt, iterations, out.as_mut()),
        _ => return Err(Error::Unsupported(format!("key derivation method {method}"))),
    }
    Ok(out)
}

/// Accepts standard or URL-safe base64, with or without padding (1Password mixes them).
pub(crate) fn b64(s: &str) -> Result<Vec<u8>, Error> {
    let s = s.trim();
    for enc in [&BASE64URL_NOPAD, &BASE64URL, &BASE64_NOPAD, &BASE64] {
        if let Ok(v) = enc.decode(s.as_bytes()) {
            return Ok(v);
        }
    }
    Err(Error::Protocol("invalid base64"))
}

pub(crate) fn b64url(data: &[u8]) -> String {
    BASE64URL_NOPAD.encode(data)
}

pub(crate) fn aes_gcm_decrypt(key: &[u8], iv: &[u8], ciphertext: &[u8]) -> Result<Zeroizing<Vec<u8>>, Error> {
    if iv.len() != 12 {
        return Err(Error::Protocol("invalid GCM nonce"));
    }
    let cipher = Aes256Gcm::new_from_slice(key).map_err(|_| Error::Protocol("invalid AES key"))?;
    let nonce = Nonce::try_from(iv).map_err(|_| Error::Protocol("invalid GCM nonce"))?;
    cipher
        .decrypt(&nonce, Payload { msg: ciphertext, aad: &[] })
        .map(Zeroizing::new)
        .map_err(|_| Error::Decrypt)
}

pub(crate) fn aes_gcm_encrypt(key: &[u8], plaintext: &[u8]) -> Result<([u8; 12], Vec<u8>), Error> {
    let mut iv = [0u8; 12];
    getrandom::fill(&mut iv).map_err(|_| Error::Protocol("system RNG failure"))?;
    let cipher = Aes256Gcm::new_from_slice(key).map_err(|_| Error::Protocol("invalid AES key"))?;
    let nonce = Nonce::try_from(&iv[..]).map_err(|_| Error::Protocol("invalid GCM nonce"))?;
    let ct = cipher.encrypt(&nonce, Payload { msg: plaintext, aad: &[] }).map_err(|_| Error::Decrypt)?;
    Ok((iv, ct))
}

pub(crate) fn random_bytes<const N: usize>() -> Result<[u8; N], Error> {
    let mut b = [0u8; N];
    getrandom::fill(&mut b).map_err(|_| Error::Protocol("system RNG failure"))?;
    Ok(b)
}

/// 26 random base32 characters, the format 1Password uses for device UUIDs.
pub(crate) fn random_uuid() -> Result<String, Error> {
    const ALPHABET: &[u8] = b"abcdefghijklmnopqrstuvwxyz234567";
    let bytes = random_bytes::<26>()?;
    Ok(bytes.iter().map(|b| ALPHABET[(*b & 31) as usize] as char).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_variants() {
        assert_eq!(b64("aGk").unwrap(), b"hi");
        assert_eq!(b64("aGk=").unwrap(), b"hi");
        assert_eq!(b64("-_8").unwrap(), [0xfb, 0xff]);
        assert_eq!(b64("+/8=").unwrap(), [0xfb, 0xff]);
    }

    #[test]
    fn aes_roundtrip() {
        let key = [7u8; 32];
        let (iv, ct) = aes_gcm_encrypt(&key, b"secret").unwrap();
        assert_eq!(&aes_gcm_decrypt(&key, &iv, &ct).unwrap()[..], b"secret");
        assert!(aes_gcm_decrypt(&[8u8; 32], &iv, &ct).is_err());
    }

    #[test]
    fn normalization() {
        // "e" + combining acute (NFKD form) == precomposed "é" after NFKD; surrounding spaces trimmed.
        assert_eq!(*normalize_password("  caf\u{e9} "), "cafe\u{301}");
        assert_eq!(normalize_username(" Ana@Example.COM "), "ana@example.com");
        assert_eq!(random_uuid().unwrap().len(), 26);
    }
}
