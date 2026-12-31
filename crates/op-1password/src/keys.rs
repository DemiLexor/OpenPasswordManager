//! Secret Key parsing, encrypted JWK containers and the keychain that unwraps
//! keysets → vault keys → items.

use std::collections::HashMap;

use rsa::{BoxedUint, Oaep, PrivateKey};
use serde_json::Value;
use zeroize::{Zeroize, Zeroizing};

use crate::Error;
use crate::crypto::{aes_gcm_decrypt, aes_gcm_encrypt, b64, b64url, hkdf};

/// The 1Password Secret Key (`A3-XXXXXX-XXXXXX-XXXXX-XXXXX-XXXXX-XXXXX`).
pub(crate) struct AccountKey {
    pub format: String,
    pub uuid: String,
    key: Zeroizing<String>,
}

impl AccountKey {
    pub fn parse(s: &str) -> Result<Self, Error> {
        let s: Zeroizing<String> = Zeroizing::new(s.trim().to_uppercase().chars().filter(|c| *c != '-' && !c.is_whitespace()).collect());
        let ok = match s.get(..2) {
            Some("A2") => s.len() == 33,
            Some("A3") => s.len() == 34,
            _ => false,
        };
        if !ok || !s.is_ascii() {
            return Err(Error::InvalidSecretKey);
        }
        Ok(AccountKey { format: s[..2].to_string(), uuid: s[2..8].to_string(), key: Zeroizing::new(s[8..].to_string()) })
    }

    /// `HKDF(ikm = key, salt = uuid, info = format) XOR bytes` — the second secret of 2SKD.
    pub fn combine_with(&self, bytes: &[u8; 32]) -> Zeroizing<[u8; 32]> {
        let mut h = hkdf(&self.format, self.key.as_bytes(), self.uuid.as_bytes());
        for (a, b) in h.iter_mut().zip(bytes) {
            *a ^= b;
        }
        h
    }
}

/// `{kid, enc, cty, iv, data}` as found everywhere in the API.
pub(crate) struct Encrypted {
    pub kid: String,
    pub enc: String,
    pub iv: Option<Vec<u8>>,
    pub data: Vec<u8>,
}

impl Encrypted {
    pub fn parse(v: &Value) -> Result<Self, Error> {
        let str_of = |k: &str| v.get(k).and_then(Value::as_str);
        Ok(Encrypted {
            kid: str_of("kid").ok_or(Error::Protocol("missing kid"))?.to_string(),
            enc: str_of("enc").ok_or(Error::Protocol("missing enc"))?.to_string(),
            iv: str_of("iv").map(b64).transpose()?,
            data: b64(str_of("data").ok_or(Error::Protocol("missing data"))?)?,
        })
    }

    pub fn seal(kid: &str, key: &[u8], plaintext: &[u8]) -> Result<Value, Error> {
        let (iv, ct) = aes_gcm_encrypt(key, plaintext)?;
        Ok(serde_json::json!({ "kid": kid, "enc": "A256GCM", "cty": "b5+jwk+json", "iv": b64url(&iv), "data": b64url(&ct) }))
    }
}

pub(crate) struct AesKey {
    key: Zeroizing<Vec<u8>>,
}

impl AesKey {
    pub fn new(key: &[u8]) -> Self {
        AesKey { key: Zeroizing::new(key.to_vec()) }
    }
    pub fn bytes(&self) -> &[u8] {
        &self.key
    }
}

#[derive(Default)]
pub(crate) struct Keychain {
    aes: HashMap<String, AesKey>,
    rsa: HashMap<String, PrivateKey>,
}

const OAEP_SHA1: &str = "RSA-OAEP";
const OAEP_SHA256: &str = "RSA-OAEP-256";

impl Keychain {
    pub fn add_aes(&mut self, id: &str, key: AesKey) {
        self.aes.insert(id.to_string(), key);
    }

    pub fn can_decrypt(&self, e: &Encrypted) -> bool {
        match e.enc.as_str() {
            "A256GCM" => self.aes.contains_key(&e.kid),
            OAEP_SHA1 | OAEP_SHA256 => self.rsa.contains_key(&e.kid),
            _ => false,
        }
    }

    pub fn decrypt(&self, e: &Encrypted) -> Result<Zeroizing<Vec<u8>>, Error> {
        match e.enc.as_str() {
            "A256GCM" => {
                let key = self.aes.get(&e.kid).ok_or(Error::Protocol("AES key not found"))?;
                aes_gcm_decrypt(key.bytes(), e.iv.as_deref().ok_or(Error::Protocol("missing iv"))?, &e.data)
            }
            OAEP_SHA1 | OAEP_SHA256 => {
                let key = self.rsa.get(&e.kid).ok_or(Error::Protocol("RSA key not found"))?;
                let pt = if e.enc == OAEP_SHA1 {
                    key.decrypt(Oaep::<sha1::Sha1>::new(), &e.data)
                } else {
                    key.decrypt(Oaep::<sha2::Sha256>::new(), &e.data)
                };
                pt.map(Zeroizing::new).map_err(|_| Error::Decrypt)
            }
            other => Err(Error::Unsupported(format!("encryption scheme {other}"))),
        }
    }

    pub fn decrypt_json(&self, e: &Encrypted) -> Result<Value, Error> {
        let pt = self.decrypt(e)?;
        serde_json::from_slice(&pt).map_err(|_| Error::Protocol("decrypted data is not JSON"))
    }

    /// Unwraps a symmetric JWK (`{kid, k}`) and stores it under its kid.
    pub fn unwrap_aes(&mut self, e: &Encrypted) -> Result<String, Error> {
        let mut jwk = self.decrypt_json(e)?;
        let kid = jwk.get("kid").and_then(Value::as_str).ok_or(Error::Protocol("AES JWK without kid"))?.to_string();
        let k = Zeroizing::new(b64(jwk.get("k").and_then(Value::as_str).ok_or(Error::Protocol("AES JWK without k"))?)?);
        if k.len() != 32 {
            return Err(Error::Protocol("AES JWK is not 256-bit"));
        }
        wipe_json(&mut jwk);
        self.aes.insert(kid.clone(), AesKey::new(&k));
        Ok(kid)
    }

    /// Unwraps an RSA private JWK (`{kid, n, e, d, p, q, ...}`) and stores it under its kid.
    pub fn unwrap_rsa(&mut self, e: &Encrypted) -> Result<(), Error> {
        let mut jwk = self.decrypt_json(e)?;
        let get = |k: &str| -> Result<Zeroizing<Vec<u8>>, Error> {
            Ok(Zeroizing::new(b64(jwk.get(k).and_then(Value::as_str).ok_or(Error::Protocol("incomplete RSA JWK"))?)?))
        };
        let kid = jwk.get("kid").and_then(Value::as_str).ok_or(Error::Protocol("RSA JWK without kid"))?.to_string();
        let (n, ex, d, p, q) = (get("n")?, get("e")?, get("d")?, get("p")?, get("q")?);
        let big = |b: &[u8]| BoxedUint::from_be_slice_vartime(b);
        let key = PrivateKey::from_components(big(&n), big(&ex), big(&d), vec![big(&p), big(&q)])
            .map_err(|_| Error::Protocol("invalid RSA key"))?;
        wipe_json(&mut jwk);
        self.rsa.insert(kid, key);
        Ok(())
    }
}

/// Best-effort wipe of the string values of a decrypted JWK.
fn wipe_json(v: &mut Value) {
    match v {
        Value::String(s) => s.zeroize(),
        Value::Object(m) => m.values_mut().for_each(wipe_json),
        Value::Array(a) => a.iter_mut().for_each(wipe_json),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secret_key_formats() {
        let k = AccountKey::parse("a3-abcdef-ghijkl-mnopq-rstuv-wxyz2-34567").unwrap();
        assert_eq!(k.format, "A3");
        assert_eq!(k.uuid, "ABCDEF");
        assert!(AccountKey::parse("A3-ABC").is_err());
        assert!(AccountKey::parse("OP1-XXXXX-XXXXX-XXXXX-XXXXX-XXXXXX").is_err());
        // XOR with zero returns the HKDF of the key itself; XOR twice returns the input.
        let x = [42u8; 32];
        let once = k.combine_with(&x);
        let twice = k.combine_with(&once);
        assert_eq!(*twice, x);
    }

    #[test]
    fn aes_jwk_unwrap() {
        let mut kc = Keychain::default();
        kc.add_aes("mp", AesKey::new(&[1u8; 32]));
        let jwk = serde_json::json!({ "kid": "k1", "k": b64url(&[9u8; 32]), "alg": "A256GCM" }).to_string();
        let sealed = Encrypted::parse(&Encrypted::seal("mp", &[1u8; 32], jwk.as_bytes()).unwrap()).unwrap();
        assert_eq!(kc.unwrap_aes(&sealed).unwrap(), "k1");
        let item = Encrypted::parse(&Encrypted::seal("k1", &[9u8; 32], br#"{"title":"x"}"#).unwrap()).unwrap();
        assert!(kc.can_decrypt(&item));
        assert_eq!(kc.decrypt_json(&item).unwrap()["title"], "x");
    }
}
