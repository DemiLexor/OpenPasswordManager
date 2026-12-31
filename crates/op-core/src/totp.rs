//! TOTP (RFC 6238) / HOTP (RFC 4226) one-time codes, compatible with Google Authenticator,
//! Authy, Microsoft Authenticator, etc. Accepts a bare base32 secret or an `otpauth://` URI.

use data_encoding::BASE32_NOPAD;
use hmac::{Hmac, KeyInit, Mac};
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use crate::error::{Error, Result};

macro_rules! hmac_digest {
    ($hash:ty, $key:expr, $msg:expr) => {{
        let mut m = <Hmac<$hash> as KeyInit>::new_from_slice($key).expect("HMAC accepts any key length");
        m.update($msg);
        m.finalize().into_bytes().to_vec()
    }};
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum TotpAlgorithm {
    #[default]
    Sha1,
    Sha256,
    Sha512,
}

#[derive(Clone)]
pub struct Totp {
    secret: Zeroizing<Vec<u8>>,
    pub algorithm: TotpAlgorithm,
    pub digits: u32,
    pub period: u64,
    pub issuer: Option<String>,
    pub account: Option<String>,
}

impl std::fmt::Debug for Totp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Totp")
            .field("algorithm", &self.algorithm)
            .field("digits", &self.digits)
            .field("period", &self.period)
            .field("issuer", &self.issuer)
            .finish_non_exhaustive()
    }
}

impl Totp {
    pub fn new(secret: Vec<u8>, algorithm: TotpAlgorithm, digits: u32, period: u64) -> Result<Self> {
        if secret.is_empty() {
            return Err(Error::InvalidTotp("empty secret".into()));
        }
        if !(6..=8).contains(&digits) {
            return Err(Error::InvalidTotp("digits must be 6-8".into()));
        }
        if period == 0 || period > 300 {
            return Err(Error::InvalidTotp("invalid period".into()));
        }
        Ok(Totp { secret: Zeroizing::new(secret), algorithm, digits, period, issuer: None, account: None })
    }

    /// Parses either a base32 secret (`JBSW Y3DP EHPK 3PXP`) or an `otpauth://totp/...` URI.
    pub fn parse(input: &str) -> Result<Self> {
        let input = input.trim();
        if input.to_ascii_lowercase().starts_with("otpauth://") {
            Self::parse_uri(input)
        } else {
            Self::new(decode_base32(input)?, TotpAlgorithm::Sha1, 6, 30)
        }
    }

    fn parse_uri(uri: &str) -> Result<Self> {
        let rest = &uri["otpauth://".len()..];
        let (kind, rest) = rest.split_once('/').ok_or_else(|| Error::InvalidTotp("malformed URI".into()))?;
        if !kind.eq_ignore_ascii_case("totp") {
            return Err(Error::InvalidTotp("only TOTP URIs are supported".into()));
        }
        let (label, query) = rest.split_once('?').unwrap_or((rest, ""));
        let label = percent_decode(label);

        let (mut secret, mut algorithm, mut digits, mut period, mut issuer) =
            (None, TotpAlgorithm::Sha1, 6u32, 30u64, None);
        for pair in query.split('&').filter(|p| !p.is_empty()) {
            let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
            let v = percent_decode(v);
            match k.to_ascii_lowercase().as_str() {
                "secret" => secret = Some(decode_base32(&v)?),
                "algorithm" => {
                    algorithm = match v.to_ascii_uppercase().as_str() {
                        "SHA1" => TotpAlgorithm::Sha1,
                        "SHA256" => TotpAlgorithm::Sha256,
                        "SHA512" => TotpAlgorithm::Sha512,
                        other => return Err(Error::InvalidTotp(format!("unknown algorithm {other}"))),
                    }
                }
                "digits" => digits = v.parse().map_err(|_| Error::InvalidTotp("bad digits".into()))?,
                "period" => period = v.parse().map_err(|_| Error::InvalidTotp("bad period".into()))?,
                "issuer" => issuer = Some(v),
                _ => {}
            }
        }
        let secret = secret.ok_or_else(|| Error::InvalidTotp("missing secret".into()))?;
        let mut t = Self::new(secret, algorithm, digits, period)?;
        let (label_issuer, account) = match label.split_once(':') {
            Some((i, a)) => (Some(i.trim().to_string()), Some(a.trim().to_string())),
            None if !label.is_empty() => (None, Some(label.trim().to_string())),
            None => (None, None),
        };
        t.issuer = issuer.or(label_issuer);
        t.account = account;
        Ok(t)
    }

    /// Code valid at `unix_time` (seconds).
    pub fn code_at(&self, unix_time: u64) -> String {
        self.hotp(unix_time / self.period)
    }

    /// Current code and seconds remaining until it rotates.
    pub fn now(&self) -> (String, u64) {
        let t = crate::now_unix().max(0) as u64;
        (self.code_at(t), self.period - (t % self.period))
    }

    fn hotp(&self, counter: u64) -> String {
        let msg = counter.to_be_bytes();
        let digest: Vec<u8> = match self.algorithm {
            TotpAlgorithm::Sha1 => hmac_digest!(sha1::Sha1, &self.secret, &msg),
            TotpAlgorithm::Sha256 => hmac_digest!(sha2::Sha256, &self.secret, &msg),
            TotpAlgorithm::Sha512 => hmac_digest!(sha2::Sha512, &self.secret, &msg),
        };
        let offset = (digest[digest.len() - 1] & 0x0f) as usize;
        let bin = u32::from_be_bytes([digest[offset] & 0x7f, digest[offset + 1], digest[offset + 2], digest[offset + 3]]);
        let code = bin % 10u32.pow(self.digits);
        format!("{:0width$}", code, width = self.digits as usize)
    }
}


fn decode_base32(s: &str) -> Result<Vec<u8>> {
    let cleaned: String = s
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-' && *c != '=')
        .collect::<String>()
        .to_ascii_uppercase();
    BASE32_NOPAD
        .decode(cleaned.as_bytes())
        .map_err(|_| Error::InvalidTotp("secret is not valid base32".into()))
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' if i + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).ok();
                match hex.and_then(|h| u8::from_str_radix(h, 16).ok()) {
                    Some(b) => {
                        out.push(b);
                        i += 3;
                    }
                    None => {
                        out.push(b'%');
                        i += 1;
                    }
                }
            }
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    // RFC 6238 Appendix B test vectors (8 digits).
    #[test]
    fn rfc6238_vectors() {
        let cases: [(TotpAlgorithm, &[u8]); 3] = [
            (TotpAlgorithm::Sha1, b"12345678901234567890"),
            (TotpAlgorithm::Sha256, b"12345678901234567890123456789012"),
            (TotpAlgorithm::Sha512, b"1234567890123456789012345678901234567890123456789012345678901234"),
        ];
        let expected = [
            (59u64, ["94287082", "46119246", "90693936"]),
            (1111111109, ["07081804", "68084774", "25091201"]),
            (1234567890, ["89005924", "91819424", "93441116"]),
            (20000000000, ["65353130", "77737706", "47863826"]),
        ];
        for (i, (alg, secret)) in cases.iter().enumerate() {
            let t = Totp::new(secret.to_vec(), *alg, 8, 30).unwrap();
            for (time, codes) in expected {
                assert_eq!(t.code_at(time), codes[i], "alg {alg:?} t={time}");
            }
        }
    }

    #[test]
    fn parse_base32_and_uri() {
        let t = Totp::parse("JBSW Y3DP EHPK 3PXP").unwrap();
        assert_eq!(t.digits, 6);
        let u = Totp::parse("otpauth://totp/ACME%20Co:john@example.com?secret=JBSWY3DPEHPK3PXP&issuer=ACME%20Co&digits=8&period=60&algorithm=SHA256").unwrap();
        assert_eq!(u.digits, 8);
        assert_eq!(u.period, 60);
        assert_eq!(u.algorithm, TotpAlgorithm::Sha256);
        assert_eq!(u.issuer.as_deref(), Some("ACME Co"));
        assert_eq!(u.account.as_deref(), Some("john@example.com"));
    }

    #[test]
    fn rejects_bad_secret() {
        assert!(Totp::parse("not base32 !!!").is_err());
        assert!(Totp::parse("otpauth://totp/x?digits=6").is_err());
    }
}
