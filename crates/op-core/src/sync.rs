//! Device-to-device sync of an account (zero-knowledge, no server).
//!
//! Every device of an account holds the same Account Key (it is unwrapped with the
//! master password + Secret Key on each device), so the encrypted rows of one device
//! are directly readable by the others. Sync therefore only ever moves **ciphertext**:
//!
//! 1. Both peers exchange a [`DigestEntry`] list (`kind`, `id`, `version`): no names,
//!    no URLs, nothing secret.
//! 2. Each peer sends the rows the other one is missing or has older
//!    ([`Session::sync_changes_for`]).
//! 3. Each peer applies what it received ([`Session::sync_apply`]); newer version wins
//!    (last-writer-wins on a hybrid logical clock), deletions travel as tombstones.
//!
//! Every [`SyncRecord`] carries an HMAC made with a sub-key of the Account Key, and
//! live rows must also decrypt with the receiving device's keys. A device that is not
//! part of the account can therefore neither read nor inject, roll back or delete data,
//! whatever transport is used (LAN, USB stick, a self-hosted relay…).

use hmac::{Hmac, KeyInit, Mac};
use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use uuid::Uuid;

use crate::crypto::{self, KdfParams, Key, SALT_LEN};
use crate::error::{Error, Result};
use crate::store::{aad_account_key, aad_item, aad_vault, aad_vault_key, get_meta, parse_uuid, set_meta, FORMAT_VERSION};
use crate::{Session, VaultFile};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RecordKind {
    /// Account header: KDF parameters + Account Key wrapped by the master password.
    Header,
    Vault,
    Item,
    /// Encrypted contents of an attachment (its key travels inside the item).
    File,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DigestEntry {
    pub kind: RecordKind,
    pub id: Uuid,
    pub version: i64,
}

/// One encrypted row in transit.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncRecord {
    pub kind: RecordKind,
    pub id: Uuid,
    /// Items only.
    pub vault_id: Option<Uuid>,
    pub version: i64,
    pub created_at: i64,
    pub updated_at: i64,
    pub deleted: bool,
    /// Vaults only: the vault key wrapped with the Account Key.
    #[serde(with = "b64")]
    pub wrapped_key: Vec<u8>,
    #[serde(with = "b64")]
    pub data: Vec<u8>,
    #[serde(with = "b64")]
    pub mac: Vec<u8>,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize)]
pub struct ApplyStats {
    pub applied: usize,
    /// Records ignored because the local copy is the same or newer.
    pub unchanged: usize,
    /// Items whose vault this device does not have (yet).
    pub orphaned: usize,
}

/// What a brand-new device needs to join an account: the same data that sits in the
/// vault file header. It contains no plaintext key; the Account Key inside is still
/// wrapped by the master password + Secret Key.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountHeader {
    pub account_id: Uuid,
    pub kdf: KdfParams,
    #[serde(with = "b64")]
    pub salt: Vec<u8>,
    #[serde(with = "b64")]
    pub wrapped_account_key: Vec<u8>,
    pub version: i64,
    /// Account Key wrapped by the recovery code, if one was created.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recovery: Option<crate::recovery::RecoveryWrap>,
    /// Sharing identity sealed with the Account Key (see `sharing`).
    #[serde(default, skip_serializing_if = "Option::is_none", with = "opt_b64")]
    pub identity: Option<Vec<u8>>,
}

impl VaultFile {
    /// Creates an empty vault file for an existing account (a new device). Unlock it
    /// with the account's master password + Secret Key, then sync to fill it.
    pub fn create_replica(path: impl AsRef<std::path::Path>, header: &AccountHeader) -> Result<VaultFile> {
        let path = path.as_ref();
        if path.exists() {
            return Err(Error::AlreadyExists);
        }
        header.kdf.validate()?;
        let salt: [u8; SALT_LEN] = header.salt.clone().try_into().map_err(|_| Error::Integrity)?;
        {
            let conn = rusqlite::Connection::open(path)?;
            crate::store::init_schema(&conn)?;
            let tx = conn.unchecked_transaction()?;
            set_meta(&tx, "format_version", &FORMAT_VERSION.to_le_bytes())?;
            set_meta(&tx, "account_id", header.account_id.as_bytes())?;
            set_meta(&tx, "kdf", &serde_json::to_vec(&header.kdf)?)?;
            set_meta(&tx, "salt", &salt)?;
            set_meta(&tx, "wrapped_account_key", &header.wrapped_account_key)?;
            set_meta(&tx, "header_version", &header.version.to_le_bytes())?;
            crate::recovery::store(&tx, header.recovery.as_ref())?;
            crate::sharing::store_identity_blob(&tx, header.identity.as_deref())?;
            set_meta(&tx, "revision", &0i64.to_le_bytes())?;
            set_meta(&tx, "clock", &header.version.to_le_bytes())?;
            tx.commit()?;
        }
        VaultFile::open(path)
    }
}

impl Session {
    /// Key for authenticating the sync transport between devices of this account
    /// (e.g. the pre-shared key of an encrypted LAN channel).
    pub fn sync_transport_key(&self) -> Result<Key> {
        crypto::derive_subkey(&self.account_key, "op/v1/sync-transport")
    }

    /// Stable random identifier of this device (created on first use).
    pub fn device_id(&self) -> Result<Uuid> {
        match get_meta(self.conn(), "device_id") {
            Ok(b) => Uuid::from_slice(&b).map_err(|_| Error::Integrity),
            Err(Error::NotFound(_)) => {
                let id = Uuid::new_v4();
                set_meta(self.conn(), "device_id", id.as_bytes())?;
                Ok(id)
            }
            Err(e) => Err(e),
        }
    }

    /// The account header, for adding a new device ([`VaultFile::create_replica`]).
    pub fn account_header(&self) -> Result<AccountHeader> {
        Ok(AccountHeader {
            account_id: self.file.account_id,
            kdf: self.file.kdf,
            salt: self.file.salt.to_vec(),
            wrapped_account_key: get_meta(self.conn(), "wrapped_account_key")?,
            version: self.header_version()?,
            recovery: crate::recovery::load(self.conn())?,
            identity: crate::sharing::load_identity_blob(self.conn())?,
        })
    }

    fn header_version(&self) -> Result<i64> {
        match get_meta(self.conn(), "header_version") {
            Ok(b) => Ok(i64::from_le_bytes(b.try_into().map_err(|_| Error::Integrity)?)),
            Err(Error::NotFound(_)) => Ok(0),
            Err(e) => Err(e),
        }
    }

    /// `(kind, id, version)` of every row, tombstones included.
    pub fn sync_digest(&self) -> Result<Vec<DigestEntry>> {
        let mut out = vec![DigestEntry { kind: RecordKind::Header, id: self.file.account_id, version: self.header_version()? }];
        for (kind, table) in [(RecordKind::Vault, "vaults"), (RecordKind::Item, "items"), (RecordKind::File, "files")] {
            let mut stmt = self.conn().prepare(&format!("SELECT id, version FROM {table}"))?;
            let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))?;
            for row in rows {
                let (id, version) = row?;
                out.push(DigestEntry { kind, id: parse_uuid(&id)?, version });
            }
        }
        Ok(out)
    }

    /// Records the peer (described by its digest) is missing or has an older copy of.
    pub fn sync_changes_for(&self, peer: &[DigestEntry]) -> Result<Vec<SyncRecord>> {
        let theirs: std::collections::HashMap<(RecordKind, Uuid), i64> = peer.iter().map(|e| ((e.kind, e.id), e.version)).collect();
        let mut out = Vec::new();
        for e in self.sync_digest()? {
            let newer = theirs.get(&(e.kind, e.id)).is_none_or(|&v| e.version > v);
            // A header nobody changed yet (version 0) is never pushed.
            if newer && !(e.kind == RecordKind::Header && e.version == 0) {
                out.push(self.export_record(e.kind, e.id)?);
            }
        }
        Ok(out)
    }

    pub(crate) fn export_record(&self, kind: RecordKind, id: Uuid) -> Result<SyncRecord> {
        let mut rec = match kind {
            RecordKind::Header => {
                let h = self.account_header()?;
                SyncRecord {
                    kind,
                    id,
                    vault_id: None,
                    version: h.version,
                    created_at: 0,
                    updated_at: 0,
                    deleted: false,
                    wrapped_key: h.wrapped_account_key.clone(),
                    data: serde_json::to_vec(&h)?,
                    mac: Vec::new(),
                }
            }
            RecordKind::Vault => self.conn().query_row(
                "SELECT version, created_at, updated_at, deleted, wrapped_key, data FROM vaults WHERE id = ?1",
                [id.to_string()],
                |r| {
                    Ok(SyncRecord {
                        kind,
                        id,
                        vault_id: None,
                        version: r.get(0)?,
                        created_at: r.get(1)?,
                        updated_at: r.get(2)?,
                        deleted: r.get::<_, i64>(3)? != 0,
                        wrapped_key: r.get(4)?,
                        data: r.get(5)?,
                        mac: Vec::new(),
                    })
                },
            )?,
            RecordKind::File => self.conn().query_row(
                "SELECT version, created_at, updated_at, deleted, data FROM files WHERE id = ?1",
                [id.to_string()],
                |r| {
                    Ok(SyncRecord {
                        kind,
                        id,
                        vault_id: None,
                        version: r.get(0)?,
                        created_at: r.get(1)?,
                        updated_at: r.get(2)?,
                        deleted: r.get::<_, i64>(3)? != 0,
                        wrapped_key: Vec::new(),
                        data: r.get(4)?,
                        mac: Vec::new(),
                    })
                },
            )?,
            RecordKind::Item => {
                let (rec, vault) = self.conn().query_row(
                    "SELECT version, created_at, updated_at, deleted, data, vault_id FROM items WHERE id = ?1",
                    [id.to_string()],
                    |r| {
                        Ok((
                            SyncRecord {
                                kind,
                                id,
                                vault_id: None,
                                version: r.get(0)?,
                                created_at: r.get(1)?,
                                updated_at: r.get(2)?,
                                deleted: r.get::<_, i64>(3)? != 0,
                                wrapped_key: Vec::new(),
                                data: r.get(4)?,
                                mac: Vec::new(),
                            },
                            r.get::<_, String>(5)?,
                        ))
                    },
                )?;
                SyncRecord { vault_id: Some(parse_uuid(&vault)?), ..rec }
            }
        };
        rec.mac = self.record_mac(&rec)?;
        Ok(rec)
    }

    fn record_mac(&self, r: &SyncRecord) -> Result<Vec<u8>> {
        let key = crypto::derive_subkey(&self.account_key, "op/v1/sync-record")?;
        let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(key.as_bytes()).map_err(|_| Error::Integrity)?;
        mac.update(b"op/v1/sync-record\n");
        let kind: &[u8] = match r.kind {
            RecordKind::Header => b"h",
            RecordKind::Vault => b"v",
            RecordKind::Item => b"i",
            RecordKind::File => b"f",
        };
        let vault = r.vault_id.map(|v| v.as_bytes().to_vec()).unwrap_or_default();
        for field in [
            kind,
            self.file.account_id.as_bytes(),
            r.id.as_bytes(),
            &vault,
            &r.version.to_le_bytes(),
            &r.created_at.to_le_bytes(),
            &r.updated_at.to_le_bytes(),
            &[r.deleted as u8],
            &r.wrapped_key,
            &r.data,
        ] {
            mac.update(&(field.len() as u64).to_le_bytes());
            mac.update(field);
        }
        Ok(mac.finalize().into_bytes().to_vec())
    }

    /// Applies records received from another device of this account. All-or-nothing:
    /// a single record that fails authentication rejects the whole batch.
    pub fn sync_apply(&mut self, mut records: Vec<SyncRecord>) -> Result<ApplyStats> {
        for r in &records {
            if !crypto::ct_eq(&r.mac, &self.record_mac(r)?) {
                return Err(Error::Integrity);
            }
        }
        // Header first, then vaults (their keys are needed to check items).
        records.sort_by_key(|r| r.kind);
        let mut stats = ApplyStats::default();
        let mut new_keys = Vec::new();
        let mut dropped_keys = Vec::new();
        let mut header = None;

        let tx = self.conn().unchecked_transaction()?;
        let mut max_seen = 0;
        for r in records {
            max_seen = max_seen.max(r.version);
            match r.kind {
                RecordKind::Header => {
                    if r.id != self.file.account_id || r.version <= self.header_version()? {
                        stats.unchanged += 1;
                        continue;
                    }
                    let h: AccountHeader = serde_json::from_slice(&r.data)?;
                    if h.account_id != self.file.account_id || h.version != r.version {
                        return Err(Error::Integrity);
                    }
                    h.kdf.validate()?;
                    let salt: [u8; SALT_LEN] = h.salt.clone().try_into().map_err(|_| Error::Integrity)?;
                    set_meta(&tx, "salt", &salt)?;
                    set_meta(&tx, "kdf", &serde_json::to_vec(&h.kdf)?)?;
                    set_meta(&tx, "wrapped_account_key", &h.wrapped_account_key)?;
                    set_meta(&tx, "header_version", &h.version.to_le_bytes())?;
                    crate::recovery::store(&tx, h.recovery.as_ref())?;
                    crate::sharing::store_identity_blob(&tx, h.identity.as_deref())?;
                    header = Some((salt, h.kdf));
                    stats.applied += 1;
                }
                RecordKind::Vault | RecordKind::Item | RecordKind::File if self.travel_skips(&r) => {
                    stats.unchanged += 1;
                    continue;
                }
                RecordKind::Vault => {
                    if !self.is_newer("vaults", &r)? {
                        stats.unchanged += 1;
                        continue;
                    }
                    if r.deleted {
                        dropped_keys.push(r.id);
                    } else {
                        // Must unwrap with our Account Key and decrypt with that vault key.
                        let raw = crypto::open(&self.account_key, &aad_vault_key(&r.id), &r.wrapped_key)?;
                        let key = Key::from_slice(&raw)?;
                        crypto::open(&key, &aad_vault(&r.id), &r.data)?;
                        new_keys.push((r.id, key));
                    }
                    let rev = self.next_revision()?;
                    tx.execute(
                        "INSERT INTO vaults(id, wrapped_key, data, created_at, updated_at, revision, deleted, version)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
                         ON CONFLICT(id) DO UPDATE SET wrapped_key = excluded.wrapped_key, data = excluded.data,
                           created_at = excluded.created_at, updated_at = excluded.updated_at, revision = excluded.revision,
                           deleted = excluded.deleted, version = excluded.version",
                        params![r.id.to_string(), r.wrapped_key, r.data, r.created_at, r.updated_at, rev, r.deleted as i64, r.version],
                    )?;
                    stats.applied += 1;
                }
                RecordKind::File => {
                    if !self.is_newer("files", &r)? {
                        stats.unchanged += 1;
                        continue;
                    }
                    // Can't be decrypted here without the item (the key lives in it):
                    // authenticity comes from the record HMAC checked above.
                    if r.deleted != r.data.is_empty() || r.data.len() > crate::attachments::MAX_ATTACHMENT_BYTES + 64 * 1024 {
                        return Err(Error::Integrity);
                    }
                    let rev = self.next_revision()?;
                    tx.execute(
                        "INSERT INTO files(id, data, created_at, updated_at, revision, deleted, version)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                         ON CONFLICT(id) DO UPDATE SET data = excluded.data, created_at = excluded.created_at,
                           updated_at = excluded.updated_at, revision = excluded.revision,
                           deleted = excluded.deleted, version = excluded.version",
                        params![r.id.to_string(), r.data, r.created_at, r.updated_at, rev, r.deleted as i64, r.version],
                    )?;
                    stats.applied += 1;
                }
                RecordKind::Item => {
                    let vault_id = r.vault_id.ok_or(Error::Integrity)?;
                    if !self.is_newer("items", &r)? {
                        stats.unchanged += 1;
                        continue;
                    }
                    if !r.deleted {
                        let key = new_keys.iter().find(|(id, _)| *id == vault_id).map(|(_, k)| k).or_else(|| self.vault_keys.get(&vault_id));
                        let Some(key) = key else {
                            stats.orphaned += 1;
                            continue;
                        };
                        crypto::open(key, &aad_item(&vault_id, &r.id), &r.data)?;
                    }
                    let rev = self.next_revision()?;
                    tx.execute(
                        "INSERT INTO items(id, vault_id, data, created_at, updated_at, revision, deleted, version)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
                         ON CONFLICT(id) DO UPDATE SET vault_id = excluded.vault_id, data = excluded.data,
                           created_at = excluded.created_at, updated_at = excluded.updated_at, revision = excluded.revision,
                           deleted = excluded.deleted, version = excluded.version",
                        params![r.id.to_string(), vault_id.to_string(), r.data, r.created_at, r.updated_at, rev, r.deleted as i64, r.version],
                    )?;
                    stats.applied += 1;
                }
            }
        }
        // Keep our clock ahead of everything we have seen.
        if max_seen > self.clock()? {
            set_meta(&tx, "clock", &max_seen.to_le_bytes())?;
        }
        if stats.applied > 0 {
            self.update_manifest()?;
        }
        tx.commit()?;

        for id in dropped_keys {
            self.vault_keys.remove(&id);
        }
        self.vault_keys.extend(new_keys);
        if let Some((salt, kdf)) = header {
            self.file.salt = salt;
            self.file.kdf = kdf;
        }
        Ok(stats)
    }

    /// Last-writer-wins: higher version wins; on an exact tie the larger ciphertext
    /// wins, so both devices pick the same row.
    fn is_newer(&self, table: &str, r: &SyncRecord) -> Result<bool> {
        let local: Option<(i64, Vec<u8>)> = self
            .conn()
            .query_row(&format!("SELECT version, data FROM {table} WHERE id = ?1"), [r.id.to_string()], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })
            .optional()?;
        Ok(match local {
            None => true,
            Some((v, data)) => (r.version, &r.data) > (v, &data),
        })
    }
}

/// Checks that an [`AccountHeader`] can be unlocked with these credentials, without
/// creating any file (used before joining an account on a new device).
pub fn verify_header(header: &AccountHeader, master_password: &str, secret_key: &crate::SecretKey) -> Result<()> {
    header.kdf.validate()?;
    let kek = crypto::derive_kek(master_password, secret_key.as_bytes(), &header.salt, header.kdf)?;
    crypto::open(&kek, &aad_account_key(&header.account_id), &header.wrapped_account_key).map_err(|_| Error::InvalidCredentials)?;
    Ok(())
}

pub(crate) mod b64 {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(v: &[u8], s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&data_encoding::BASE64.encode(v))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<u8>, D::Error> {
        let s = String::deserialize(d)?;
        data_encoding::BASE64.decode(s.as_bytes()).map_err(serde::de::Error::custom)
    }
}

pub(crate) mod opt_b64 {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(v: &Option<Vec<u8>>, s: S) -> Result<S::Ok, S::Error> {
        match v {
            Some(b) => s.serialize_str(&data_encoding::BASE64.encode(b)),
            None => s.serialize_none(),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Vec<u8>>, D::Error> {
        match Option::<String>::deserialize(d)? {
            Some(t) => data_encoding::BASE64.decode(t.as_bytes()).map(Some).map_err(serde::de::Error::custom),
            None => Ok(None),
        }
    }
}
