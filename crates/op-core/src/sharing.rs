//! Sharing between different people, without any server.
//!
//! * **Identity**: every account has an X25519 key (to receive encrypted data) and an
//!   Ed25519 key (to sign what it sends). The private part is sealed with the Account
//!   Key and travels in the account header, so all your devices share it.
//! * **Contact card** (`OPID1-…`): your name and public keys, to send to someone by
//!   chat or e-mail. A **safety code** computed from both cards lets you check, on the
//!   phone or face to face, that nobody swapped it on the way.
//! * **Sealed box**: data for one person = ephemeral X25519 + HKDF-SHA256 +
//!   XChaCha20-Poly1305. Only the holder of the private key opens it.
//! * **Share package** (`.opshare`): a copy of one or more items, either for a contact
//!   (sealed to them and signed by you) or for anyone who has the share code
//!   (`OPS-…`, 160 bits). It can carry an expiry date, checked when it is opened.

use data_encoding::BASE32_NOPAD;
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use hkdf::Hkdf;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;
use x25519_dalek::{PublicKey as XPublic, StaticSecret};
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

use crate::crypto::{self, Key};
use crate::error::{Error, Result};
use crate::model::ItemData;
use crate::now_unix;
use crate::store::{Session, get_meta, set_meta};

const IDENTITY_META: &str = "identity";

fn aad_identity(account: &Uuid) -> Vec<u8> {
    format!("op/v1/identity|{account}").into_bytes()
}

/// This account's private identity (both keys derive from one 32-byte seed).
#[derive(Zeroize, ZeroizeOnDrop)]
pub struct Identity {
    seed: [u8; 32],
}

impl Identity {
    fn x_secret(&self) -> StaticSecret {
        let mut k = Zeroizing::new([0u8; 32]);
        Hkdf::<Sha256>::new(None, &self.seed).expand(b"op/v1/identity/x25519", &mut k[..]).expect("valid length");
        StaticSecret::from(*k)
    }
    fn signing(&self) -> SigningKey {
        let mut k = Zeroizing::new([0u8; 32]);
        Hkdf::<Sha256>::new(None, &self.seed).expand(b"op/v1/identity/ed25519", &mut k[..]).expect("valid length");
        SigningKey::from_bytes(&k)
    }
    pub fn public(&self, name: &str) -> Contact {
        Contact {
            name: clean_name(name),
            x25519: XPublic::from(&self.x_secret()).to_bytes(),
            ed25519: self.signing().verifying_key().to_bytes(),
        }
    }
    pub fn sign(&self, msg: &[u8]) -> [u8; 64] {
        self.signing().sign(msg).to_bytes()
    }
    /// Opens a [`seal_to`] box addressed to this identity.
    pub fn open(&self, aad: &[u8], sealed: &[u8]) -> Result<Zeroizing<Vec<u8>>> {
        let (eph, ct) = sealed.split_at_checked(32).ok_or(Error::Integrity)?;
        let eph: [u8; 32] = eph.try_into().map_err(|_| Error::Integrity)?;
        let me = XPublic::from(&self.x_secret()).to_bytes();
        let shared = self.x_secret().diffie_hellman(&XPublic::from(eph));
        crypto::open(&box_key(shared.as_bytes(), &eph, &me)?, aad, ct)
    }
}

fn clean_name(name: &str) -> String {
    name.trim().chars().filter(|c| !c.is_control()).take(64).collect()
}

/// Someone's public identity (also yours, to give to others).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Contact {
    pub name: String,
    #[serde(with = "hex32")]
    pub x25519: [u8; 32],
    #[serde(with = "hex32")]
    pub ed25519: [u8; 32],
}

mod hex32 {
    use serde::{Deserialize, Deserializer, Serializer};
    pub fn serialize<S: Serializer>(v: &[u8; 32], s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&data_encoding::HEXLOWER.encode(v))
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<[u8; 32], D::Error> {
        let v = data_encoding::HEXLOWER.decode(String::deserialize(d)?.as_bytes()).map_err(serde::de::Error::custom)?;
        v.try_into().map_err(|_| serde::de::Error::custom("expected 32 bytes"))
    }
}

const CARD_PREFIX: &str = "OPID1-";

impl Contact {
    /// Short stable id (16 hex chars) used in file names and lists.
    pub fn fingerprint(&self) -> String {
        let h = Sha256::digest([&self.ed25519[..], &self.x25519[..]].concat());
        data_encoding::HEXLOWER.encode(&h[..8])
    }

    /// `OPID1-XXXX…`: version, keys, name and a checksum, in base32.
    pub fn card(&self) -> String {
        let mut b = Vec::with_capacity(70 + self.name.len());
        b.extend_from_slice(&self.x25519);
        b.extend_from_slice(&self.ed25519);
        b.extend_from_slice(self.name.as_bytes());
        let sum = Sha256::digest(&b);
        b.extend_from_slice(&sum[..4]);
        let enc = BASE32_NOPAD.encode(&b);
        let groups: Vec<&str> = enc.as_bytes().chunks(6).map(|c| std::str::from_utf8(c).unwrap_or("")).collect();
        format!("{CARD_PREFIX}{}", groups.join("-"))
    }

    pub fn parse_card(text: &str) -> Result<Contact> {
        let t: String = text.chars().filter(|c| !c.is_whitespace()).collect::<String>().to_ascii_uppercase();
        let body = t.strip_prefix(CARD_PREFIX).ok_or_else(|| Error::InvalidParams("not a contact card".into()))?;
        let b = BASE32_NOPAD.decode(body.replace('-', "").as_bytes()).map_err(|_| Error::InvalidParams("damaged contact card".into()))?;
        if b.len() < 68 {
            return Err(Error::InvalidParams("damaged contact card".into()));
        }
        let (data, sum) = b.split_at(b.len() - 4);
        if Sha256::digest(data)[..4] != *sum {
            return Err(Error::InvalidParams("damaged contact card".into()));
        }
        let name = String::from_utf8(data[64..].to_vec()).map_err(|_| Error::InvalidParams("damaged contact card".into()))?;
        let c = Contact { name: clean_name(&name), x25519: data[..32].try_into().unwrap_or_default(), ed25519: data[32..64].try_into().unwrap_or_default() };
        VerifyingKey::from_bytes(&c.ed25519).map_err(|_| Error::InvalidParams("damaged contact card".into()))?;
        Ok(c)
    }

    /// Verifies an Ed25519 signature made by this contact.
    pub fn verify(&self, msg: &[u8], sig: &[u8]) -> bool {
        let (Ok(vk), Ok(sig)) = (VerifyingKey::from_bytes(&self.ed25519), Signature::from_slice(sig)) else { return false };
        vk.verify(msg, &sig).is_ok()
    }
}

/// Safety code of two identities (same on both sides): 30 digits in groups of five.
pub fn safety_code(a: &Contact, b: &Contact) -> String {
    let mut ids = [[&a.ed25519[..], &a.x25519[..]].concat(), [&b.ed25519[..], &b.x25519[..]].concat()];
    ids.sort();
    let mut h = Sha256::new();
    h.update(b"op/v1/safety-code");
    h.update(&ids[0]);
    h.update(&ids[1]);
    let d = h.finalize();
    (0..6)
        .map(|i| {
            let n = u32::from_be_bytes([0, d[i * 3], d[i * 3 + 1], d[i * 3 + 2]]) % 100_000;
            format!("{n:05}")
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn box_key(shared: &[u8], eph: &[u8; 32], recipient: &[u8; 32]) -> Result<Key> {
    let mut salt = [0u8; 64];
    salt[..32].copy_from_slice(eph);
    salt[32..].copy_from_slice(recipient);
    let mut k = Zeroizing::new([0u8; 32]);
    Hkdf::<Sha256>::new(Some(&salt), shared).expand(b"op/v1/sealed-box", &mut k[..]).map_err(|_| Error::Integrity)?;
    Ok(Key::from_bytes(*k))
}

/// Encrypts `plaintext` so that only `to` can open it.
pub fn seal_to(to: &Contact, aad: &[u8], plaintext: &[u8]) -> Result<Vec<u8>> {
    let eph_secret = StaticSecret::from(crypto::random_array::<32>()?);
    let eph = XPublic::from(&eph_secret).to_bytes();
    let shared = eph_secret.diffie_hellman(&XPublic::from(to.x25519));
    let mut out = eph.to_vec();
    out.extend(crypto::seal(&box_key(shared.as_bytes(), &eph, &to.x25519)?, aad, plaintext)?);
    Ok(out)
}

impl Session {
    /// This account's identity, created on first use. Creating it bumps the account
    /// header so your other devices receive it with the next sync.
    pub fn identity(&self) -> Result<Identity> {
        let aad = aad_identity(&self.file.account_id);
        match get_meta(self.conn(), IDENTITY_META) {
            Ok(blob) => {
                let seed = crypto::open(&self.account_key, &aad, &blob)?;
                Ok(Identity { seed: seed.as_slice().try_into().map_err(|_| Error::Integrity)? })
            }
            Err(Error::NotFound(_)) => {
                let seed: [u8; 32] = crypto::random_array()?;
                let blob = crypto::seal(&self.account_key, &aad, &seed)?;
                let tx = self.conn().unchecked_transaction()?;
                set_meta(&tx, IDENTITY_META, &blob)?;
                let hv = self.next_version()?;
                set_meta(&tx, "header_version", &hv.to_le_bytes())?;
                tx.commit()?;
                Ok(Identity { seed })
            }
            Err(e) => Err(e),
        }
    }

    /// Re-seals the identity with a new Account Key (key rotation keeps your identity,
    /// so contacts and groups keep working).
    pub(crate) fn reseal_identity(&self, tx: &rusqlite::Connection, new_account_key: &Key) -> Result<()> {
        if let Ok(blob) = get_meta(self.conn(), IDENTITY_META) {
            let aad = aad_identity(&self.file.account_id);
            let seed = crypto::open(&self.account_key, &aad, &blob)?;
            set_meta(tx, IDENTITY_META, &crypto::seal(new_account_key, &aad, &seed)?)?;
        }
        Ok(())
    }
}

pub(crate) fn load_identity_blob(conn: &rusqlite::Connection) -> Result<Option<Vec<u8>>> {
    match get_meta(conn, IDENTITY_META) {
        Ok(b) => Ok(Some(b)),
        Err(Error::NotFound(_)) => Ok(None),
        Err(e) => Err(e),
    }
}

pub(crate) fn store_identity_blob(conn: &rusqlite::Connection, blob: Option<&[u8]>) -> Result<()> {
    if let Some(b) = blob {
        set_meta(conn, IDENTITY_META, b)?;
    }
    Ok(())
}

// --------------------------------------------------------------- share packages

const MAGIC: &[u8; 8] = b"OPSHARE1";
const CODE_PREFIX: &str = "OPS";

/// The code that opens a share package made "for anyone with the code".
#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct ShareCode([u8; 20]);

impl ShareCode {
    pub fn display(&self) -> Zeroizing<String> {
        let enc = Zeroizing::new(BASE32_NOPAD.encode(&self.0));
        let groups: Vec<&str> = (0..8).map(|i| &enc[i * 4..i * 4 + 4]).collect();
        Zeroizing::new(format!("{CODE_PREFIX}-{}", groups.join("-")))
    }
    pub fn parse(input: &str) -> Result<Self> {
        let cleaned = Zeroizing::new(input.chars().filter(|c| !c.is_whitespace() && *c != '-').collect::<String>().to_ascii_uppercase());
        let body = cleaned.strip_prefix(CODE_PREFIX).ok_or(Error::InvalidCredentials)?;
        let bytes = Zeroizing::new(BASE32_NOPAD.decode(body.as_bytes()).map_err(|_| Error::InvalidCredentials)?);
        Ok(ShareCode(bytes.as_slice().try_into().map_err(|_| Error::InvalidCredentials)?))
    }
    fn key(&self, salt: &[u8]) -> Result<Key> {
        let mut k = Zeroizing::new([0u8; 32]);
        Hkdf::<Sha256>::new(Some(salt), &self.0).expand(b"op/v1/share-code", &mut k[..]).map_err(|_| Error::Integrity)?;
        Ok(Key::from_bytes(*k))
    }
}

#[derive(Serialize, Deserialize)]
struct Payload {
    created: i64,
    expires: Option<i64>,
    /// The sender (always present for contact shares; optional for code shares).
    from: Option<Contact>,
    items: Vec<ItemData>,
    /// Ed25519 signature of the sender over the canonical JSON of the fields above.
    #[serde(default, with = "crate::sync::b64")]
    sig: Vec<u8>,
}

impl Payload {
    fn signed_bytes(&self) -> Result<Vec<u8>> {
        Ok(serde_json::to_vec(&(self.created, self.expires, &self.from, &self.items))?)
    }
}

/// Items prepared for sharing: no attachments (their contents live elsewhere), no
/// passkey private keys and no password history.
fn shareable(items: &[ItemData]) -> Vec<ItemData> {
    items
        .iter()
        .map(|d| {
            let mut d = d.redacted();
            d.attachments.clear();
            d.passkey = None;
            d.password_history.clear();
            d.favorite = false;
            d.archived = false;
            d
        })
        .collect()
}

pub enum ShareTo<'a> {
    /// Anyone with the returned code (and the file).
    Code,
    /// One contact; signed with the sender's identity.
    Contact(&'a Contact),
}

/// Builds a `.opshare` file. Returns it and, for [`ShareTo::Code`], the code.
pub fn share(identity: &Identity, my_name: &str, items: &[ItemData], to: ShareTo, expires: Option<i64>) -> Result<(Vec<u8>, Option<ShareCode>)> {
    if items.is_empty() || items.len() > 500 {
        return Err(Error::InvalidParams("nothing to share".into()));
    }
    let mut p = Payload { created: now_unix(), expires, from: Some(identity.public(my_name)), items: shareable(items), sig: Vec::new() };
    p.sig = identity.sign(&p.signed_bytes()?).to_vec();
    let json = Zeroizing::new(serde_json::to_vec(&p)?);
    let mut out = MAGIC.to_vec();
    match to {
        ShareTo::Code => {
            let code = ShareCode(crypto::random_array()?);
            let salt: [u8; 16] = crypto::random_array()?;
            out.push(1);
            out.extend_from_slice(&salt);
            out.extend(crypto::seal(&code.key(&salt)?, MAGIC, &json)?);
            Ok((out, Some(code)))
        }
        ShareTo::Contact(c) => {
            out.push(2);
            out.extend(seal_to(c, MAGIC, &json)?);
            Ok((out, None))
        }
    }
}

/// An opened share package.
pub struct Opened {
    pub items: Vec<ItemData>,
    pub from: Option<Contact>,
    pub created: i64,
    pub expires: Option<i64>,
}

/// Whether a package needs a code (`true`) or is addressed to a contact (`false`).
pub fn needs_code(file: &[u8]) -> Result<bool> {
    match file.strip_prefix(&MAGIC[..]).and_then(|r| r.first()) {
        Some(1) => Ok(true),
        Some(2) => Ok(false),
        _ => Err(Error::InvalidParams("not an OpenPassword share".into())),
    }
}

/// Opens a `.opshare` file with the code, or with this account's identity.
/// Expired packages and packages whose signature does not match are refused.
pub fn open_share(file: &[u8], code: Option<&str>, identity: &Identity) -> Result<Opened> {
    let rest = file.strip_prefix(&MAGIC[..]).ok_or_else(|| Error::InvalidParams("not an OpenPassword share".into()))?;
    let (&mode, body) = rest.split_first().ok_or(Error::Integrity)?;
    let json = match mode {
        1 => {
            let code = ShareCode::parse(code.ok_or(Error::InvalidCredentials)?)?;
            let (salt, ct) = body.split_at_checked(16).ok_or(Error::Integrity)?;
            crypto::open(&code.key(salt)?, MAGIC, ct).map_err(|_| Error::InvalidCredentials)?
        }
        2 => identity.open(MAGIC, body).map_err(|_| Error::InvalidParams("this share is for someone else".into()))?,
        _ => return Err(Error::InvalidParams("unsupported share".into())),
    };
    let p: Payload = serde_json::from_slice(&json)?;
    let from = p.from.clone();
    match &from {
        Some(c) if c.verify(&p.signed_bytes()?, &p.sig) => {}
        Some(_) => return Err(Error::Integrity),
        None if mode == 2 => return Err(Error::Integrity),
        None => {}
    }
    if p.expires.is_some_and(|e| now_unix() > e) {
        return Err(Error::InvalidParams("share expired".into()));
    }
    Ok(Opened { items: p.items, from, created: p.created, expires: p.expires })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ident() -> Identity {
        Identity { seed: crypto::random_array().unwrap() }
    }

    #[test]
    fn cards_roundtrip_and_detect_damage() {
        let me = ident().public("Ana García");
        let card = me.card();
        assert!(card.starts_with("OPID1-"));
        assert_eq!(Contact::parse_card(&card.to_lowercase()).unwrap(), me);
        let mut bad = card.clone();
        bad.replace_range(10..11, if &card[10..11] == "A" { "B" } else { "A" });
        assert!(Contact::parse_card(&bad).is_err());
        assert_eq!(me.fingerprint().len(), 16);
    }

    #[test]
    fn safety_code_is_symmetric() {
        let (a, b) = (ident().public("A"), ident().public("B"));
        assert_eq!(safety_code(&a, &b), safety_code(&b, &a));
        assert_eq!(safety_code(&a, &b).len(), 35);
        assert_ne!(safety_code(&a, &b), safety_code(&a, &ident().public("C")));
    }

    #[test]
    fn sealed_box_only_opens_for_recipient() {
        let (alice, bob) = (ident(), ident());
        let sealed = seal_to(&bob.public("Bob"), b"ctx", b"secret").unwrap();
        assert_eq!(&bob.open(b"ctx", &sealed).unwrap()[..], b"secret");
        assert!(alice.open(b"ctx", &sealed).is_err());
        assert!(bob.open(b"other", &sealed).is_err());
    }

    fn item(title: &str) -> ItemData {
        let mut d = ItemData::default();
        d.title = title.into();
        d.password = Some("pw".into());
        let mut pk = crate::model::Passkey::default();
        pk.private_key = "secret".into();
        d.passkey = Some(pk);
        d
    }

    #[test]
    fn share_with_code_and_with_contact() {
        let (alice, bob, eve) = (ident(), ident(), ident());
        let (file, code) = share(&alice, "Alice", &[item("Netflix")], ShareTo::Code, None).unwrap();
        assert!(needs_code(&file).unwrap());
        let code = code.unwrap().display();
        let o = open_share(&file, Some(&code), &eve).unwrap();
        assert_eq!(o.items[0].title, "Netflix");
        assert!(o.items[0].passkey.is_none(), "passkey keys never leave");
        assert_eq!(o.from.unwrap().name, "Alice");
        assert!(matches!(open_share(&file, Some("OPS-AAAA-AAAA-AAAA-AAAA-AAAA-AAAA-AAAA-AAAA"), &eve), Err(Error::InvalidCredentials)));

        let (file, none) = share(&alice, "Alice", &[item("Bank")], ShareTo::Contact(&bob.public("Bob")), Some(now_unix() + 60)).unwrap();
        assert!(none.is_none() && !needs_code(&file).unwrap());
        let o = open_share(&file, None, &bob).unwrap();
        assert_eq!((o.items[0].title.as_str(), o.from.unwrap()), ("Bank", alice.public("Alice")));
        assert!(open_share(&file, None, &eve).is_err());

        let (file, _) = share(&alice, "Alice", &[item("Old")], ShareTo::Contact(&bob.public("Bob")), Some(now_unix() - 1)).unwrap();
        assert!(open_share(&file, None, &bob).is_err(), "expired");
    }
}
