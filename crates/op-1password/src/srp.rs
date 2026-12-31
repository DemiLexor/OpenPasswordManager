//! SRP-6a over the RFC 5054 4096-bit group, in the exact byte/hex conventions
//! 1Password's server expects ("SRPg-4096").

use num_bigint::BigUint;
use num_traits::Zero;
use unicode_normalization::UnicodeNormalization;
use zeroize::Zeroizing;

use crate::Error;
use crate::crypto::{b64url, sha256};

const N_HEX: &str = concat!(
    "FFFFFFFFFFFFFFFFC90FDAA22168C234C4C6628B80DC1CD129024E088A67CC74020BBEA63B139B22",
    "514A08798E3404DDEF9519B3CD3A431B302B0A6DF25F14374FE1356D6D51C245E485B576625E7EC6",
    "F44C42E9A637ED6B0BFF5CB6F406B7EDEE386BFB5A899FA5AE9F24117C4B1FE649286651ECE45B3D",
    "C2007CB8A163BF0598DA48361C55D39A69163FA8FD24CF5F83655D23DCA3AD961C62F356208552BB",
    "9ED529077096966D670C354E4ABC9804F1746C08CA18217C32905E462E36CE3BE39E772C180E8603",
    "9B2783A2EC07A28FB5C55DF06F4C52C9DE2BCBF6955817183995497CEA956AE515D2261898FA0510",
    "15728E5A8AAAC42DAD33170D04507A33A85521ABDF1CBA64ECFB850458DBEF0A8AEA71575D060C7D",
    "B3970F85A6E1E4C7ABF5AE8CDB0933D71E8C94E04A25619DCEE3D2261AD2EE6BF12FFA06D98A0864",
    "D87602733EC86A64521F2B18177B200CBBE117577A615D6C770988C0BAD946E208E24FA074E5AB31",
    "43DB5BFCE0FD108E4B82D120A92108011A723C12A787E6D788719A10BDBA5B2699C327186AF4E23C",
    "1A946834B6150BDA2583E9CA2AD44CE8DBBBC2DB04DE8EF92E8EFC141FBECAA6287C59474E6BC05D",
    "99B2964FA090C3A2233BA186515BE7ED1F612970CEE2D7AFB81BDD762170481CD0069127D5B05AA9",
    "93B4EA988D8FDDC186FFB7DC90A6C08F4DF435C934063199FFFFFFFFFFFFFFFF",
);

pub(crate) struct Group {
    pub n: BigUint,
    pub g: BigUint,
}

impl Group {
    pub fn rfc5054_4096() -> Self {
        Group { n: BigUint::parse_bytes(N_HEX.as_bytes(), 16).expect("valid constant"), g: BigUint::from(5u32) }
    }
}

/// Lowercase hex with leading zero nibbles stripped (may be odd-length) — what the server sends and expects.
pub(crate) fn server_hex(v: &BigUint) -> String {
    let s = v.to_str_radix(16);
    if s.is_empty() { "0".into() } else { s }
}

/// `v mod n`, left-padded to the byte length of `n`.
fn padded(v: &BigUint, n: &BigUint) -> Vec<u8> {
    let len = n.to_bytes_be().len();
    let r = (v % n).to_bytes_be();
    let mut out = vec![0u8; len.saturating_sub(r.len())];
    out.extend_from_slice(&r);
    out
}

/// `b64url(SHA256(SHA256(keyUuid) || SHA256(lower(nfkd(email)))))`.
pub(crate) fn identity(email: &str, key_uuid: &str) -> String {
    let email: String = email.trim().nfkd().collect::<String>().to_lowercase();
    let mut buf = Vec::with_capacity(64);
    buf.extend_from_slice(&sha256(key_uuid.as_bytes()));
    buf.extend_from_slice(&sha256(email.as_bytes()));
    b64url(&sha256(&buf))
}

pub(crate) struct Client {
    group: Group,
    a: Zeroizing<Vec<u8>>,
    pub big_a: BigUint,
}

impl Client {
    pub fn new() -> Result<Self, Error> {
        let group = Group::rfc5054_4096();
        let a = Zeroizing::new(crate::crypto::random_bytes::<32>()?.to_vec());
        let big_a = group.g.modpow(&BigUint::from_bytes_be(&a), &group.n);
        Ok(Client { group, a, big_a })
    }

    #[cfg(test)]
    fn with_secret(a: &[u8]) -> Self {
        let group = Group::rfc5054_4096();
        let big_a = group.g.modpow(&BigUint::from_bytes_be(a), &group.n);
        Client { group, a: Zeroizing::new(a.to_vec()), big_a }
    }

    /// Session key = `SHA256(server_hex(S))` with `S = (B − k·g^x)^(a + u·x) mod N`.
    pub fn session_key(&self, big_b: &BigUint, x: &[u8; 32]) -> Result<Zeroizing<[u8; 32]>, Error> {
        let Group { n, g } = &self.group;
        if (big_b % n).is_zero() {
            return Err(Error::Protocol("invalid SRP B"));
        }
        let mut kbuf = n.to_bytes_be();
        kbuf.extend_from_slice(&padded(g, n));
        let k = BigUint::from_bytes_be(&sha256(&kbuf));
        let mut ubuf = padded(&self.big_a, n);
        ubuf.extend_from_slice(&padded(big_b, n));
        let u = BigUint::from_bytes_be(&sha256(&ubuf));
        let x = BigUint::from_bytes_be(x);
        let a = BigUint::from_bytes_be(&self.a);

        let gx = (k * g.modpow(&x, n)) % n;
        let base = ((big_b % n) + n - gx) % n;
        let exp = a + u * x;
        let s = base.modpow(&exp, n);
        Ok(Zeroizing::new(sha256(server_hex(&s).as_bytes())))
    }

    /// `SHA256((H(N) xor H(g)) || H(identity) || salt || A || B || K)`.
    pub fn client_proof(&self, key: &[u8; 32], email: &str, key_uuid: &str, salt: &[u8], big_b: &BigUint) -> [u8; 32] {
        let hn = sha256(&self.group.n.to_bytes_be());
        let hg = sha256(&self.group.g.to_bytes_be());
        let mut buf: Vec<u8> = hn.iter().zip(hg.iter()).map(|(a, b)| a ^ b).collect();
        buf.extend_from_slice(&sha256(identity(email, key_uuid).as_bytes()));
        buf.extend_from_slice(salt);
        buf.extend_from_slice(&self.big_a.to_bytes_be());
        buf.extend_from_slice(&big_b.to_bytes_be());
        buf.extend_from_slice(key);
        sha256(&buf)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn k_matches_known_constant() {
        // Documented by the reference implementation: SHA256(N || pad(g)).
        let g = Group::rfc5054_4096();
        let mut buf = g.n.to_bytes_be();
        buf.extend_from_slice(&padded(&g.g, &g.n));
        assert_eq!(data_encoding::HEXLOWER.encode(&sha256(&buf)), "3509477ea9fca66eadb7cf7b1bd0eb508f54d3989a9c988006a7d0b338374dd2");
    }

    #[test]
    fn hex_format_strips_leading_zeros() {
        assert_eq!(server_hex(&BigUint::from(0x0abcu32)), "abc");
        assert_eq!(server_hex(&BigUint::zero()), "0");
    }

    /// Plays the server side of SRP-6a and checks both sides agree on the key.
    #[test]
    fn client_and_server_agree() {
        let grp = Group::rfc5054_4096();
        let x = [0x11u8; 32];
        let xb = BigUint::from_bytes_be(&x);
        let v = grp.g.modpow(&xb, &grp.n);
        let b = BigUint::from_bytes_be(&[0x22u8; 32]);
        let mut kbuf = grp.n.to_bytes_be();
        kbuf.extend_from_slice(&padded(&grp.g, &grp.n));
        let k = BigUint::from_bytes_be(&sha256(&kbuf));
        let big_b = (&k * &v + grp.g.modpow(&b, &grp.n)) % &grp.n;

        let client = Client::with_secret(&[0x33u8; 32]);
        let mut ubuf = padded(&client.big_a, &grp.n);
        ubuf.extend_from_slice(&padded(&big_b, &grp.n));
        let u = BigUint::from_bytes_be(&sha256(&ubuf));
        let s_server = (&client.big_a * v.modpow(&u, &grp.n)).modpow(&b, &grp.n);
        let server_key = sha256(server_hex(&s_server).as_bytes());

        assert_eq!(*client.session_key(&big_b, &x).unwrap(), server_key);
        assert!(client.session_key(&grp.n, &x).is_err(), "B ≡ 0 must be rejected");
    }
}
