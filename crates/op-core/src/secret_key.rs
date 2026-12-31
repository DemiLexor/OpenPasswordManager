//! The Secret Key: 128 random bits generated on the user's device at account creation.
//!
//! It never leaves the user's devices in plaintext (not even to a self-hosted server).
//! It is printed in the Emergency Kit and stored in the OS keychain so the user
//! normally only types the master password.
//!
//! Display format: `OP1-XXXXX-XXXXX-XXXXX-XXXXX-XXXXXX` (RFC 4648 base32, 26 chars).

use data_encoding::BASE32_NOPAD;
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

use crate::crypto::random_array;
use crate::error::{Error, Result};

const PREFIX: &str = "OP1";
const LEN: usize = 16;

#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct SecretKey([u8; LEN]);

impl SecretKey {
    pub fn generate() -> Result<Self> {
        Ok(SecretKey(random_array()?))
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    /// Human-readable form for the Emergency Kit.
    pub fn display(&self) -> Zeroizing<String> {
        let enc = Zeroizing::new(BASE32_NOPAD.encode(&self.0));
        let groups = [&enc[0..5], &enc[5..10], &enc[10..15], &enc[15..20], &enc[20..26]];
        Zeroizing::new(format!("{PREFIX}-{}", groups.join("-")))
    }

    /// Parses user input; tolerant of case, spaces and dashes.
    pub fn parse(input: &str) -> Result<Self> {
        let cleaned: Zeroizing<String> = Zeroizing::new(input
            .chars()
            .filter(|c| !c.is_whitespace() && *c != '-')
            .collect::<String>()
            .to_ascii_uppercase());
        let body = cleaned.strip_prefix(PREFIX).ok_or(Error::InvalidSecretKey)?;
        let bytes = Zeroizing::new(BASE32_NOPAD.decode(body.as_bytes()).map_err(|_| Error::InvalidSecretKey)?);
        let arr: [u8; LEN] = bytes.as_slice().try_into().map_err(|_| Error::InvalidSecretKey)?;
        Ok(SecretKey(arr))
    }
}

impl std::fmt::Debug for SecretKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SecretKey(<redacted>)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_parse_roundtrip() {
        let sk = SecretKey::generate().unwrap();
        let s = sk.display();
        assert!(s.starts_with("OP1-"));
        assert_eq!(s.len(), 3 + 1 + 26 + 4);
        assert_eq!(SecretKey::parse(&s).unwrap().as_bytes(), sk.as_bytes());
        let messy = s.to_lowercase().replace('-', " ");
        assert_eq!(SecretKey::parse(&messy).unwrap().as_bytes(), sk.as_bytes());
    }

    #[test]
    fn rejects_garbage() {
        assert!(SecretKey::parse("OP1-AAAA").is_err());
        assert!(SecretKey::parse("XX1-AAAAA-AAAAA-AAAAA-AAAAA-AAAAAA").is_err());
    }
}
