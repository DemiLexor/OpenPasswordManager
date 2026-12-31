//! Plaintext data model. These structs only exist in memory while the vault is unlocked;
//! on disk (and on any sync server) they are always serialized *and then encrypted*.
//! Note that even titles, URLs, tags and categories are encrypted — the database only
//! reveals ids, timestamps and revision numbers.

use serde::{Deserialize, Serialize};
use uuid::Uuid;
use zeroize::{Zeroize, ZeroizeOnDrop};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Category {
    #[default]
    Login,
    SecureNote,
    CreditCard,
    Identity,
    Passport,
    DriverLicense,
    SshKey,
    ApiCredential,
    CryptoWallet,
    EmailAccount,
    SoftwareLicense,
    Membership,
    Wifi,
    Server,
    Database,
    MedicalRecord,
    Insurance,
    InvestmentAccount,
    RewardProgram,
    SocialSecurity,
    OutdoorLicense,
    Document,
    BankAccount,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FieldKind {
    Text,
    /// Masked in the UI, included in Watchtower analysis.
    Password,
    /// Concealed but not a password (PIN, CVV, seed phrase...).
    Concealed,
    Url,
    Email,
    Phone,
    Date,
    /// TOTP secret or `otpauth://` URI.
    Otp,
    MultilineText,
}

#[derive(Debug, Clone, Serialize, Deserialize, Zeroize, ZeroizeOnDrop)]
pub struct Field {
    #[zeroize(skip)]
    pub id: Uuid,
    pub label: String,
    #[zeroize(skip)]
    pub kind: FieldKind,
    pub value: String,
}

/// Decrypted contents of an item.
#[derive(Debug, Clone, Serialize, Deserialize, Default, Zeroize, ZeroizeOnDrop)]
pub struct ItemData {
    #[serde(default)]
    pub title: String,
    #[zeroize(skip)]
    #[serde(default)]
    pub category: Category,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub password: Option<String>,
    #[serde(default)]
    pub urls: Vec<String>,
    /// TOTP secret or `otpauth://` URI.
    #[serde(default)]
    pub otp: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default)]
    pub fields: Vec<Field>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[zeroize(skip)]
    #[serde(default)]
    pub favorite: bool,
    #[zeroize(skip)]
    #[serde(default)]
    pub archived: bool,
    /// Unix time of the last password change (Watchtower "old passwords").
    #[zeroize(skip)]
    #[serde(default)]
    pub password_changed_at: Option<i64>,
    /// Previous passwords, newest first (bounded).
    #[serde(default)]
    pub password_history: Vec<PasswordHistoryEntry>,
    /// Files attached to the item. Their contents live (encrypted) in the `files`
    /// table; each one is encrypted with its own key, kept here.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attachments: Vec<Attachment>,
    /// A WebAuthn passkey (e.g. imported from 1Password or Bitwarden).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub passkey: Option<Passkey>,
}

impl ItemData {
    /// Copy safe to hand to the UI: attachment keys and the passkey private key are
    /// removed (they are only ever used inside the core).
    pub fn redacted(&self) -> ItemData {
        let mut d = self.clone();
        for a in &mut d.attachments {
            a.key.zeroize();
            a.key.clear();
        }
        if let Some(p) = &mut d.passkey {
            p.private_key.zeroize();
            p.private_key.clear();
        }
        d
    }
}

/// Metadata of an attached file (the contents are stored separately).
#[derive(Debug, Clone, Serialize, Deserialize, Zeroize, ZeroizeOnDrop)]
#[serde(rename_all = "camelCase")]
pub struct Attachment {
    #[zeroize(skip)]
    pub id: Uuid,
    pub name: String,
    #[zeroize(skip)]
    pub size: u64,
    #[serde(default)]
    pub mime: Option<String>,
    #[zeroize(skip)]
    pub created_at: i64,
    /// 256-bit key of this file (empty in UI copies, see [`ItemData::redacted`]).
    #[serde(with = "b64", default)]
    pub key: Vec<u8>,
}

/// A WebAuthn credential.
#[derive(Debug, Clone, Serialize, Deserialize, Zeroize, ZeroizeOnDrop, Default)]
#[serde(rename_all = "camelCase")]
pub struct Passkey {
    /// Relying party, e.g. `github.com`.
    pub rp_id: String,
    /// base64url credential id.
    pub credential_id: String,
    /// base64url user handle.
    #[serde(default)]
    pub user_handle: String,
    #[serde(default)]
    pub user_name: Option<String>,
    /// Private key as provided by the source (see `key_format`); empty in UI copies.
    #[serde(default)]
    pub private_key: String,
    /// "jwk" | "pkcs8" | "1password" (raw value of the source).
    #[serde(default)]
    pub key_format: String,
    #[zeroize(skip)]
    #[serde(default)]
    pub created_at: Option<i64>,
    #[zeroize(skip)]
    #[serde(default)]
    pub counter: Option<u32>,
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

#[derive(Debug, Clone, Serialize, Deserialize, Zeroize, ZeroizeOnDrop)]
pub struct PasswordHistoryEntry {
    pub password: String,
    #[zeroize(skip)]
    pub changed_at: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    pub id: Uuid,
    pub vault_id: Uuid,
    pub created_at: i64,
    pub updated_at: i64,
    pub revision: i64,
    pub data: ItemData,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct VaultData {
    pub name: String,
    pub icon: Option<String>,
    /// Visible while Travel Mode is enabled.
    pub safe_for_travel: bool,
    /// Set when this vault is a group shared with other people (see `groups`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<GroupLink>,
}

/// How this device reaches a shared group.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct GroupLink {
    /// "family" | "work" | "friends" | "other".
    pub kind: String,
    /// The shared folder holding the group's encrypted files.
    pub folder: String,
    /// "owner" | "member" | "viewer".
    pub role: String,
    /// The owner's identity, confirmed when joining.
    pub owner: crate::sharing::Contact,
    /// Key generation (increases when a member is removed).
    pub epoch: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Vault {
    pub id: Uuid,
    pub created_at: i64,
    pub updated_at: i64,
    pub revision: i64,
    pub data: VaultData,
}
