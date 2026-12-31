//! PassEncrypt: developer tools to hash, encode and encrypt text locally (nothing
//! leaves the device). Restored from the original OpenPassword, computed in Rust.
//!
//! * Hashes: bcrypt, Argon2id (PHC string), SHA-256/512, SHA-1 and MD5 (legacy only).
//! * Verification of bcrypt / Argon2 hashes.
//! * HMAC-SHA256, Base64 and hex.
//! * AES-256-GCM with an Argon2id-derived key (recommended), and AES-256-CBC in the
//!   OpenSSL / CryptoJS `Salted__` format, compatible with the old web version.

use aes::cipher::{BlockModeDecrypt, BlockModeEncrypt, KeyIvInit, block_padding::Pkcs7};
use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use data_encoding::{BASE64, HEXLOWER_PERMISSIVE};
use md5::Md5;
use serde::Deserialize;
use sha2::{Digest, Sha256, Sha512};
use zeroize::Zeroizing;

use crate::{CmdResult, err};

/// Inputs bigger than this are refused (it's a text tool; files go through Base64).
const MAX_INPUT: usize = 8 * 1024 * 1024;
const GCM_PREFIX: &str = "OPENC1:";

#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Op {
    Bcrypt,
    Argon2id,
    Sha256,
    Sha512,
    Sha1,
    Md5,
    Verify,
    HmacSha256,
    Base64Encode,
    Base64Decode,
    HexEncode,
    HexDecode,
    AesGcmEncrypt,
    AesGcmDecrypt,
    AesCbcEncrypt,
    AesCbcDecrypt,
}

fn bad(msg: &str) -> crate::CmdError {
    err("invalid_input", msg)
}

fn utf8(bytes: Vec<u8>) -> CmdResult<String> {
    String::from_utf8(bytes).map_err(|_| bad("not_text"))
}

fn rand<const N: usize>() -> CmdResult<[u8; N]> {
    let mut b = [0u8; N];
    getrandom::fill(&mut b).map_err(|_| err("internal", "rng"))?;
    Ok(b)
}

/// OpenSSL `EVP_BytesToKey` (MD5, 1 round): key (32) + IV (16) from password + salt.
fn evp_bytes_to_key(password: &[u8], salt: &[u8]) -> Zeroizing<[u8; 48]> {
    let mut out = Zeroizing::new([0u8; 48]);
    let mut prev: Vec<u8> = Vec::new();
    let mut filled = 0;
    while filled < 48 {
        let mut h = Md5::new();
        h.update(&prev);
        h.update(password);
        h.update(salt);
        prev = h.finalize().to_vec();
        let n = prev.len().min(48 - filled);
        out[filled..filled + n].copy_from_slice(&prev[..n]);
        filled += n;
    }
    out
}

fn gcm_key(password: &[u8], salt: &[u8]) -> CmdResult<Zeroizing<[u8; 32]>> {
    let mut key = Zeroizing::new([0u8; 32]);
    // OWASP Argon2id parameters (19 MiB, 2 passes): fine for an interactive tool.
    argon2::Argon2::default().hash_password_into(password, salt, &mut *key).map_err(|_| err("internal", "kdf"))?;
    Ok(key)
}

pub(crate) fn run(op: Op, input: &str, key: &str, cost: u32) -> CmdResult<String> {
    if input.len() > MAX_INPUT || key.len() > 4096 {
        return Err(bad("too_large"));
    }
    let needs_key = matches!(op, Op::HmacSha256 | Op::AesGcmEncrypt | Op::AesGcmDecrypt | Op::AesCbcEncrypt | Op::AesCbcDecrypt | Op::Verify);
    if needs_key && key.is_empty() {
        return Err(bad("key_required"));
    }
    let hex = |b: &[u8]| data_encoding::HEXLOWER.encode(b);
    Ok(match op {
        Op::Bcrypt => bcrypt::hash(input, cost.clamp(4, 15)).map_err(|_| bad("bcrypt"))?,
        Op::Argon2id => {
            use argon2::password_hash::PasswordHasher;
            argon2::Argon2::default().hash_password(input.as_bytes()).map_err(|_| err("internal", "argon2"))?.to_string()
        }
        Op::Sha256 => hex(&Sha256::digest(input.as_bytes())),
        Op::Sha512 => hex(&Sha512::digest(input.as_bytes())),
        Op::Sha1 => hex(&sha1::Sha1::digest(input.as_bytes())),
        Op::Md5 => hex(&Md5::digest(input.as_bytes())),
        // `key` holds the hash to check the input against.
        Op::Verify => {
            let h = key.trim();
            let ok = if h.starts_with("$2") {
                bcrypt::verify(input, h).map_err(|_| bad("hash_format"))?
            } else if h.starts_with("$argon2") {
                use argon2::password_hash::PasswordVerifier;
                let parsed = argon2::password_hash::phc::PasswordHash::new(h).map_err(|_| bad("hash_format"))?;
                argon2::Argon2::default().verify_password(input.as_bytes(), &parsed).is_ok()
            } else {
                return Err(bad("hash_format"));
            };
            if ok { "match" } else { "no_match" }.to_string()
        }
        Op::HmacSha256 => {
            use hmac::Mac;
            let mut m = <hmac::Hmac<Sha256> as hmac::KeyInit>::new_from_slice(key.as_bytes()).map_err(|_| bad("key"))?;
            m.update(input.as_bytes());
            hex(&m.finalize().into_bytes())
        }
        Op::Base64Encode => BASE64.encode(input.as_bytes()),
        Op::Base64Decode => {
            let clean: String = input.chars().filter(|c| !c.is_whitespace()).collect();
            let clean = clean.replace('-', "+").replace('_', "/");
            let padded = format!("{clean}{}", "=".repeat((4 - clean.len() % 4) % 4));
            utf8(BASE64.decode(padded.as_bytes()).map_err(|_| bad("base64"))?)?
        }
        Op::HexEncode => hex(input.as_bytes()),
        Op::HexDecode => {
            let clean: String = input.chars().filter(|c| c.is_ascii_hexdigit()).collect();
            utf8(HEXLOWER_PERMISSIVE.decode(clean.as_bytes()).map_err(|_| bad("hex"))?)?
        }
        Op::AesGcmEncrypt => {
            let salt: [u8; 16] = rand()?;
            let nonce: [u8; 12] = rand()?;
            let k = gcm_key(key.as_bytes(), &salt)?;
            let c = Aes256Gcm::new_from_slice(&*k).map_err(|_| err("internal", "aes"))?;
            let ct = c.encrypt(&Nonce::try_from(&nonce[..]).map_err(|_| err("internal", "nonce"))?, input.as_bytes()).map_err(|_| err("internal", "aes"))?;
            format!("{GCM_PREFIX}{}", BASE64.encode(&[&salt[..], &nonce[..], &ct].concat()))
        }
        Op::AesGcmDecrypt => {
            let body = input.trim().strip_prefix(GCM_PREFIX).ok_or_else(|| bad("format"))?;
            let raw = BASE64.decode(body.as_bytes()).map_err(|_| bad("format"))?;
            if raw.len() < 16 + 12 + 16 {
                return Err(bad("format"));
            }
            let k = gcm_key(key.as_bytes(), &raw[..16])?;
            let c = Aes256Gcm::new_from_slice(&*k).map_err(|_| err("internal", "aes"))?;
            let nonce = Nonce::try_from(&raw[16..28]).map_err(|_| bad("format"))?;
            utf8(c.decrypt(&nonce, &raw[28..]).map_err(|_| bad("wrong_key"))?)?
        }
        Op::AesCbcEncrypt => {
            let salt: [u8; 8] = rand()?;
            let kiv = evp_bytes_to_key(key.as_bytes(), &salt);
            let enc = cbc::Encryptor::<aes::Aes256>::new_from_slices(&kiv[..32], &kiv[32..]).map_err(|_| err("internal", "aes"))?;
            let ct = enc.encrypt_padded_vec::<Pkcs7>(input.as_bytes());
            BASE64.encode(&[b"Salted__".as_slice(), &salt, &ct].concat())
        }
        Op::AesCbcDecrypt => {
            let clean: String = input.chars().filter(|c| !c.is_whitespace()).collect();
            let raw = BASE64.decode(clean.as_bytes()).map_err(|_| bad("format"))?;
            if raw.len() < 32 || &raw[..8] != b"Salted__" {
                return Err(bad("format"));
            }
            let kiv = evp_bytes_to_key(key.as_bytes(), &raw[8..16]);
            let dec = cbc::Decryptor::<aes::Aes256>::new_from_slices(&kiv[..32], &kiv[32..]).map_err(|_| err("internal", "aes"))?;
            utf8(dec.decrypt_padded_vec::<Pkcs7>(&raw[16..]).map_err(|_| bad("wrong_key"))?)?
        }
    })
}

#[tauri::command]
pub(crate) async fn passencrypt(op: Op, input: String, key: Option<String>, cost: Option<u32>) -> CmdResult<String> {
    let (input, key) = (Zeroizing::new(input), Zeroizing::new(key.unwrap_or_default()));
    tauri::async_runtime::spawn_blocking(move || run(op, &input, &key, cost.unwrap_or(10)))
        .await
        .map_err(|e| err("internal", e.to_string()))?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_vectors() {
        assert_eq!(run(Op::Sha256, "abc", "", 0).unwrap(), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(run(Op::Md5, "abc", "", 0).unwrap(), "900150983cd24fb0d6963f7d28e17f72");
        assert_eq!(run(Op::Sha1, "abc", "", 0).unwrap(), "a9993e364706816aba3e25717850c26c9cd0d89d");
        assert_eq!(run(Op::HmacSha256, "The quick brown fox jumps over the lazy dog", "key", 0).unwrap(),
            "f7bc83f430538424b13298e6aa6fb143ef4d59a14946175997479dbc2d1a3cd8");
        assert_eq!(run(Op::Base64Encode, "hola ñ", "", 0).unwrap(), "aG9sYSDDsQ==");
        assert_eq!(run(Op::Base64Decode, "aG9sYSDDsQ", "", 0).unwrap(), "hola ñ");
        assert_eq!(run(Op::HexDecode, &run(Op::HexEncode, "hi", "", 0).unwrap(), "", 0).unwrap(), "hi");
    }

    #[test]
    fn password_hashes_verify() {
        let b = run(Op::Bcrypt, "secreto", "", 4).unwrap();
        assert!(b.starts_with("$2"));
        assert_eq!(run(Op::Verify, "secreto", &b, 0).unwrap(), "match");
        assert_eq!(run(Op::Verify, "otro", &b, 0).unwrap(), "no_match");
        let a = run(Op::Argon2id, "secreto", "", 0).unwrap();
        assert!(a.starts_with("$argon2id$"));
        assert_eq!(run(Op::Verify, "secreto", &a, 0).unwrap(), "match");
        assert!(run(Op::Verify, "x", "plain", 0).is_err());
    }

    #[test]
    fn aes_roundtrips_and_openssl_compat() {
        let g = run(Op::AesGcmEncrypt, "texto secreto", "clave", 0).unwrap();
        assert_eq!(run(Op::AesGcmDecrypt, &g, "clave", 0).unwrap(), "texto secreto");
        assert!(run(Op::AesGcmDecrypt, &g, "mala", 0).is_err());
        let c = run(Op::AesCbcEncrypt, "texto secreto", "clave", 0).unwrap();
        assert!(c.starts_with("U2FsdGVkX1"));
        assert_eq!(run(Op::AesCbcDecrypt, &c, "clave", 0).unwrap(), "texto secreto");
        // `printf Message | openssl enc -aes-256-cbc -md md5 -pass pass:"Secret Passphrase" -S 0102030405060708`
        // (the format CryptoJS.AES uses), with the Salted__ header.
        let openssl = "U2FsdGVkX18BAgMEBQYHCGosKONLn+DRJZB/oE3Jhew=";
        assert_eq!(run(Op::AesCbcDecrypt, openssl, "Secret Passphrase", 0).unwrap(), "Message");
        assert!(run(Op::AesGcmEncrypt, "x", "", 0).is_err());
    }
}
