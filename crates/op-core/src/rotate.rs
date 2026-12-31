//! Revoking lost devices: **key rotation**.
//!
//! Every device of an account holds the Account Key. To cut off a lost or stolen
//! device, [`Session::rotate_keys`] replaces everything it knows:
//!
//! * a new **Secret Key** (the old one, which may sit in the lost device's keychain,
//!   becomes useless) and optionally a new master password;
//! * a new **Account Key**: the sync transport key, the LAN discovery tag and the
//!   record HMAC key all derive from it, so the old device can no longer find, connect
//!   to, read from or write to the other devices;
//! * a new **Vault Key** per vault, with every vault and item re-encrypted.
//!
//! Row versions are kept, so a trusted device that re-joins with
//! [`Session::merge_from`] only contributes edits that are really newer.
//! Data the lost device already had stays protected by the *old* master password +
//! Secret Key; the app recommends changing the most important passwords.

use std::collections::HashMap;

use rusqlite::{OptionalExtension, params};
use uuid::Uuid;

use crate::crypto::{self, KdfParams, Key, SALT_LEN};
use crate::error::{Error, Result};
use crate::secret_key::SecretKey;
use crate::store::{MIN_MASTER_PASSWORD_LEN, aad_account_key, aad_item, aad_vault, aad_vault_key, parse_uuid, set_meta};
use crate::Session;

type Row = (String, Vec<u8>);

/// A vault or item row of the file being merged in.
struct SourceRow {
    id: String,
    /// Items only.
    vault: String,
    data: Vec<u8>,
    created: i64,
    updated: i64,
    deleted: bool,
    version: i64,
}

fn source_rows(s: &Session, table: &str) -> Result<Vec<SourceRow>> {
    let vault = if table == "items" { "vault_id" } else { "''" };
    let mut stmt = s.conn().prepare(&format!("SELECT id, {vault}, data, created_at, updated_at, deleted, version FROM {table}"))?;
    let rows = stmt
        .query_map([], |r| {
            Ok(SourceRow {
                id: r.get(0)?,
                vault: r.get(1)?,
                data: r.get(2)?,
                created: r.get(3)?,
                updated: r.get(4)?,
                deleted: r.get::<_, i64>(5)? != 0,
                version: r.get(6)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    Ok(rows)
}

impl Session {
    /// Rotates the Secret Key, Account Key and every Vault Key (see the module docs).
    /// Requires the current credentials. Returns the new Secret Key, which the caller
    /// must show to the user as a new Emergency Kit.
    pub fn rotate_keys(&mut self, password: &str, secret_key: &SecretKey, new_password: Option<&str>) -> Result<SecretKey> {
        self.verify_credentials(password, secret_key)?;
        // The Travel Mode capsule is sealed with the current keys: rotating now would
        // make the hidden vaults unrecoverable from it.
        if self.travel_active() {
            return Err(Error::InvalidParams("travel mode is on".into()));
        }
        let password = match new_password {
            Some(p) if p.chars().count() < MIN_MASTER_PASSWORD_LEN => {
                return Err(Error::InvalidParams("master password is too short".into()));
            }
            Some(p) => p,
            None => password,
        };
        let account = self.file.account_id;
        let new_sk = SecretKey::generate()?;
        let new_ak = Key::generate()?;
        let salt: [u8; SALT_LEN] = crypto::random_array()?;
        let kdf = KdfParams::DEFAULT.max_with(self.file.kdf);
        let kek = crypto::derive_kek(password, new_sk.as_bytes(), &salt, kdf)?;
        let wrapped_ak = crypto::seal(&kek, &aad_account_key(&account), new_ak.as_bytes())?;

        // Re-encrypt everything in memory first; nothing is written if any row fails.
        let mut new_vk: HashMap<Uuid, Key> = HashMap::new();
        let mut vaults = Vec::new();
        for (id, data) in self.rows("SELECT id, data FROM vaults WHERE deleted = 0")? {
            let vid = parse_uuid(&id)?;
            let plain = crypto::open(self.vault_key(&vid)?, &aad_vault(&vid), &data)?;
            // A group's key is shared with its members: keep it (only re-wrap it).
            let is_group = serde_json::from_slice::<crate::model::VaultData>(&plain).is_ok_and(|d| d.group.is_some());
            let key = if is_group { Key::from_slice(self.vault_key(&vid)?.as_bytes())? } else { Key::generate()? };
            let wrapped = crypto::seal(&new_ak, &aad_vault_key(&vid), key.as_bytes())?;
            vaults.push((id, wrapped, crypto::seal(&key, &aad_vault(&vid), &plain)?));
            new_vk.insert(vid, key);
        }
        let mut items = Vec::new();
        for (id, vault, data) in self.item_rows()? {
            let (iid, vid) = (parse_uuid(&id)?, parse_uuid(&vault)?);
            let plain = crypto::open(self.vault_key(&vid)?, &aad_item(&vid, &iid), &data)?;
            let key = new_vk.get(&vid).ok_or(Error::Integrity)?;
            items.push((id, crypto::seal(key, &aad_item(&vid, &iid), &plain)?));
        }
        let settings = self.settings_blob()?;

        let tx = self.file.conn.unchecked_transaction()?;
        for (id, wrapped, data) in &vaults {
            tx.execute("UPDATE vaults SET wrapped_key = ?2, data = ?3 WHERE id = ?1", params![id, wrapped, data])?;
        }
        for (id, data) in &items {
            tx.execute("UPDATE items SET data = ?2 WHERE id = ?1", params![id, data])?;
        }
        // The icon cache is keyed and encrypted with the old Account Key: drop it.
        tx.execute("DELETE FROM meta WHERE key LIKE 'icon:%' OR key LIKE 'cache:%'", [])?;
        set_meta(&tx, "salt", &salt)?;
        set_meta(&tx, "kdf", &serde_json::to_vec(&kdf)?)?;
        set_meta(&tx, "wrapped_account_key", &wrapped_ak)?;
        // The recovery code wraps the old Account Key: it must be created again.
        crate::recovery::store(&tx, None)?;
        self.reseal_identity(&tx, &new_ak)?;
        let hv = self.next_version()?;
        set_meta(&tx, "header_version", &hv.to_le_bytes())?;

        let old_ak = std::mem::replace(&mut self.account_key, new_ak);
        let old_vk = std::mem::replace(&mut self.vault_keys, new_vk);
        let finish = (|| {
            if let Some(s) = &settings {
                self.set_settings_blob(s)?;
            }
            self.update_manifest()?;
            tx.commit()?;
            Ok(())
        })();
        if let Err(e) = finish {
            self.account_key = old_ak;
            self.vault_keys = old_vk;
            return Err(e);
        }
        self.file.salt = salt;
        self.file.kdf = kdf;
        Ok(new_sk)
    }

    /// Re-joining after a key rotation: copies from `old` (this device's previous
    /// file, same account, previous keys) every vault and item that is newer than the
    /// copy received from the rotated device, re-encrypted with the current keys.
    /// Returns how many rows were taken from `old`.
    ///
    /// Apply the rotated device's records (`sync_apply`) **before** calling this: a
    /// vault missing here gets a fresh key, which is only right for vaults that the
    /// rotated device doesn't have either.
    pub fn merge_from(&mut self, old: &Session) -> Result<usize> {
        if old.file.account_id != self.file.account_id {
            return Err(Error::InvalidParams("different account".into()));
        }
        let mut merged = 0;
        let tx = self.file.conn.unchecked_transaction()?;
        let mut new_keys: Vec<(Uuid, Key)> = Vec::new();
        let mut dropped = Vec::new();

        for SourceRow { id, data, created, updated, deleted, version, .. } in source_rows(old, "vaults")? {
            if !self.older_here("vaults", &id, version)? {
                continue;
            }
            let vid = parse_uuid(&id)?;
            let (wrapped, blob) = if deleted {
                dropped.push(vid);
                (Vec::new(), Vec::new())
            } else {
                let plain = crypto::open(old.vault_key(&vid)?, &aad_vault(&vid), &data)?;
                let key = match self.vault_keys.get(&vid) {
                    Some(k) => Key::from_slice(k.as_bytes())?,
                    None => Key::generate()?,
                };
                let wrapped = crypto::seal(&self.account_key, &aad_vault_key(&vid), key.as_bytes())?;
                let blob = crypto::seal(&key, &aad_vault(&vid), &plain)?;
                new_keys.push((vid, key));
                (wrapped, blob)
            };
            let rev = self.next_revision()?;
            tx.execute(
                "INSERT INTO vaults(id, wrapped_key, data, created_at, updated_at, revision, deleted, version)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
                 ON CONFLICT(id) DO UPDATE SET wrapped_key = excluded.wrapped_key, data = excluded.data,
                   created_at = excluded.created_at, updated_at = excluded.updated_at, revision = excluded.revision,
                   deleted = excluded.deleted, version = excluded.version",
                params![id, wrapped, blob, created, updated, rev, deleted as i64, version],
            )?;
            merged += 1;
        }
        for id in &dropped {
            self.vault_keys.remove(id);
        }
        self.vault_keys.extend(new_keys);

        for SourceRow { id, vault, data, created, updated, deleted, version } in source_rows(old, "items")? {
            if !self.older_here("items", &id, version)? {
                continue;
            }
            let (iid, vid) = (parse_uuid(&id)?, parse_uuid(&vault)?);
            let blob = if deleted {
                Vec::new()
            } else {
                let Some(key) = self.vault_keys.get(&vid) else { continue }; // vault deleted meanwhile
                let plain = crypto::open(old.vault_key(&vid)?, &aad_item(&vid, &iid), &data)?;
                crypto::seal(key, &aad_item(&vid, &iid), &plain)?
            };
            let rev = self.next_revision()?;
            tx.execute(
                "INSERT INTO items(id, vault_id, data, created_at, updated_at, revision, deleted, version)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
                 ON CONFLICT(id) DO UPDATE SET vault_id = excluded.vault_id, data = excluded.data,
                   created_at = excluded.created_at, updated_at = excluded.updated_at, revision = excluded.revision,
                   deleted = excluded.deleted, version = excluded.version",
                params![id, vault, blob, created, updated, rev, deleted as i64, version],
            )?;
            merged += 1;
        }
        // File rows are encrypted with per-file keys kept inside the items, so they are
        // copied as they are.
        let mut stmt = old.conn().prepare("SELECT id, data, created_at, updated_at, deleted, version FROM files")?;
        let files: Vec<(String, Vec<u8>, i64, i64, i64, i64)> =
            stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)))?.collect::<rusqlite::Result<_>>()?;
        drop(stmt);
        for (id, data, created, updated, deleted, version) in files {
            if !self.older_here("files", &id, version)? {
                continue;
            }
            let rev = self.next_revision()?;
            tx.execute(
                "INSERT INTO files(id, data, created_at, updated_at, revision, deleted, version) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                 ON CONFLICT(id) DO UPDATE SET data = excluded.data, created_at = excluded.created_at, updated_at = excluded.updated_at,
                   revision = excluded.revision, deleted = excluded.deleted, version = excluded.version",
                params![id, data, created, updated, rev, deleted, version],
            )?;
            merged += 1;
        }
        let clock = old.clock()?.max(self.clock()?);
        set_meta(&tx, "clock", &clock.to_le_bytes())?;
        self.update_manifest()?;
        tx.commit()?;
        Ok(merged)
    }

    fn older_here(&self, table: &str, id: &str, version: i64) -> Result<bool> {
        let local: Option<i64> =
            self.conn().query_row(&format!("SELECT version FROM {table} WHERE id = ?1"), [id], |r| r.get(0)).optional()?;
        Ok(local.is_none_or(|v| version > v))
    }

    fn rows(&self, sql: &str) -> Result<Vec<Row>> {
        let mut stmt = self.conn().prepare(sql)?;
        let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<rusqlite::Result<_>>()?;
        Ok(rows)
    }

    fn item_rows(&self) -> Result<Vec<(String, String, Vec<u8>)>> {
        let mut stmt = self.conn().prepare("SELECT id, vault_id, data FROM items WHERE deleted = 0")?;
        let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?.collect::<rusqlite::Result<_>>()?;
        Ok(rows)
    }
}

