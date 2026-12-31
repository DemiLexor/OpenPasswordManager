//! Encrypted local vault file (`*.opvault`, an SQLite database).
//!
//! Key hierarchy:
//! ```text
//! master password ─┐
//!                  ├─ derive_kek ──► KEK ──wraps──► Account Key ──wraps──► Vault Key(s) ──encrypt──► items
//! Secret Key ──────┘
//! ```
//! * Changing the master password only re-wraps the Account Key (items are untouched).
//! * Each vault has its own key, which later enables sharing a single vault with
//!   another person or device without exposing the rest.
//! * The same encrypted rows are what gets synced to a self-hosted server, which
//!   therefore never sees any plaintext or key (zero-knowledge).

use std::collections::HashMap;
use std::path::Path;

use hmac::{Hmac, KeyInit, Mac};
use rusqlite::config::DbConfig;
use rusqlite::{Connection, OptionalExtension, params};
use sha2::Sha256;
use uuid::Uuid;
use zeroize::Zeroizing;

use crate::crypto::{self, KdfParams, Key, SALT_LEN};
use crate::error::{Error, Result};
use crate::model::{Item, ItemData, PasswordHistoryEntry, Vault, VaultData};
use crate::now_unix;
use crate::secret_key::SecretKey;

pub const FORMAT_VERSION: u32 = 1;
const MAX_PASSWORD_HISTORY: usize = 20;
/// 2 = the integrity manifest also covers each row's sync version;
/// 3 = it also covers attached files.
const MANIFEST_FORMAT: u32 = 3;
pub const MIN_MASTER_PASSWORD_LEN: usize = 10;

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS meta (
    key   TEXT PRIMARY KEY,
    value BLOB NOT NULL
);
CREATE TABLE IF NOT EXISTS vaults (
    id          TEXT PRIMARY KEY,
    wrapped_key BLOB NOT NULL,
    data        BLOB NOT NULL,
    created_at  INTEGER NOT NULL,
    updated_at  INTEGER NOT NULL,
    revision    INTEGER NOT NULL,
    deleted     INTEGER NOT NULL DEFAULT 0,
    version     INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE IF NOT EXISTS items (
    id          TEXT PRIMARY KEY,
    vault_id    TEXT NOT NULL,
    data        BLOB NOT NULL,
    created_at  INTEGER NOT NULL,
    updated_at  INTEGER NOT NULL,
    revision    INTEGER NOT NULL,
    deleted     INTEGER NOT NULL DEFAULT 0,
    version     INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE IF NOT EXISTS files (
    id          TEXT PRIMARY KEY,
    data        BLOB NOT NULL,
    created_at  INTEGER NOT NULL,
    updated_at  INTEGER NOT NULL,
    revision    INTEGER NOT NULL,
    deleted     INTEGER NOT NULL DEFAULT 0,
    version     INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS items_vault ON items(vault_id);
CREATE INDEX IF NOT EXISTS items_revision ON items(revision);
";

fn aad_cache(account: &Uuid, name: &str) -> Vec<u8> {
    format!("op/v1/cache|{account}|{name}").into_bytes()
}
pub(crate) fn aad_account_key(account: &Uuid) -> Vec<u8> {
    format!("op/v1/account-key|{account}").into_bytes()
}
pub(crate) fn aad_vault_key(vault: &Uuid) -> Vec<u8> {
    format!("op/v1/vault-key|{vault}").into_bytes()
}
pub(crate) fn aad_vault(vault: &Uuid) -> Vec<u8> {
    format!("op/v1/vault|{vault}").into_bytes()
}
pub(crate) fn aad_item(vault: &Uuid, item: &Uuid) -> Vec<u8> {
    format!("op/v1/item|{vault}|{item}").into_bytes()
}

fn aad_icon(account: &Uuid, host: &str) -> Vec<u8> {
    format!("op/v1/icon|{account}|{host}").into_bytes()
}
fn aad_settings(account: &Uuid) -> Vec<u8> {
    format!("op/v1/settings|{account}").into_bytes()
}

/// Configures a new, empty database file and creates the tables.
pub(crate) fn init_schema(conn: &Connection) -> Result<()> {
    configure(conn)?;
    conn.execute_batch(SCHEMA)?;
    Ok(())
}

/// Hardens the SQLite connection. Vault files can come from untrusted places
/// (restored backups, files copied from another computer), so the schema is never
/// trusted to run SQL functions and "defensive" mode blocks low-level corruption tricks.
fn configure(conn: &Connection) -> Result<()> {
    conn.set_db_config(DbConfig::SQLITE_DBCONFIG_DEFENSIVE, true)?;
    conn.set_db_config(DbConfig::SQLITE_DBCONFIG_TRUSTED_SCHEMA, false)?;
    conn.set_db_config(DbConfig::SQLITE_DBCONFIG_ENABLE_TRIGGER, false)?;
    conn.set_db_config(DbConfig::SQLITE_DBCONFIG_ENABLE_VIEW, false)?;
    conn.pragma_update(None, "journal_mode", "WAL")?;
    conn.pragma_update(None, "secure_delete", "ON")?;
    conn.pragma_update(None, "temp_store", "MEMORY")?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    Ok(())
}

/// Rejects files whose schema contains anything we did not create (triggers, views,
/// extra tables), which could otherwise be used to smuggle logic into the vault.
fn verify_schema(conn: &Connection) -> Result<()> {
    const ALLOWED: &[(&str, &str)] = &[
        ("table", "meta"),
        ("table", "vaults"),
        ("table", "items"),
        ("table", "files"),
        ("index", "sqlite_autoindex_files_1"),
        ("index", "items_vault"),
        ("index", "items_revision"),
        ("index", "sqlite_autoindex_meta_1"),
        ("index", "sqlite_autoindex_vaults_1"),
        ("index", "sqlite_autoindex_items_1"),
    ];
    let mut stmt = conn.prepare("SELECT type, name FROM sqlite_master")?;
    let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
    for row in rows {
        let (kind, name) = row?;
        if !ALLOWED.iter().any(|(k, n)| *k == kind && *n == name) {
            return Err(Error::InvalidParams(format!("unexpected database object {kind} {name}")));
        }
    }
    Ok(())
}

pub(crate) fn get_meta(conn: &Connection, key: &str) -> Result<Vec<u8>> {
    conn.query_row("SELECT value FROM meta WHERE key = ?1", [key], |r| r.get(0))
        .optional()?
        .ok_or_else(|| Error::NotFound(format!("meta {key}")))
}

pub(crate) fn set_meta(conn: &Connection, key: &str, value: &[u8]) -> Result<()> {
    conn.execute(
        "INSERT INTO meta(key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![key, value],
    )?;
    Ok(())
}

/// Adds the sync `version` column to files created before sync existed. Existing rows
/// get a version derived from their last-modified time.
fn migrate(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS files (id TEXT PRIMARY KEY, data BLOB NOT NULL, created_at INTEGER NOT NULL,
         updated_at INTEGER NOT NULL, revision INTEGER NOT NULL, deleted INTEGER NOT NULL DEFAULT 0, version INTEGER NOT NULL DEFAULT 0);",
    )?;
    for table in ["vaults", "items"] {
        let has: bool = conn
            .prepare(&format!("SELECT 1 FROM pragma_table_info('{table}') WHERE name = 'version'"))?
            .exists([])?;
        if !has {
            conn.execute_batch(&format!(
                "ALTER TABLE {table} ADD COLUMN version INTEGER NOT NULL DEFAULT 0;
                 UPDATE {table} SET version = (updated_at * 1000) << 16;"
            ))?;
        }
    }
    Ok(())
}

/// JSON padded with trailing spaces (still valid JSON) to a multiple of 256 bytes,
/// so the ciphertext length in the vault and its backups doesn't reveal how long a
/// password, note or title is.
fn padded_json<T: serde::Serialize>(v: &T) -> Result<Zeroizing<Vec<u8>>> {
    let mut json = Zeroizing::new(serde_json::to_vec(v)?);
    let len = json.len().div_ceil(256).max(1) * 256;
    json.resize(len, b' ');
    Ok(json)
}

pub(crate) fn parse_uuid(s: &str) -> Result<Uuid> {
    Uuid::parse_str(s).map_err(|_| Error::Integrity)
}

/// A vault file that is opened but still **locked**: no key material in memory.
pub struct VaultFile {
    pub(crate) conn: Connection,
    pub(crate) account_id: Uuid,
    pub(crate) kdf: KdfParams,
    pub(crate) salt: [u8; SALT_LEN],
}

impl VaultFile {
    /// Creates a brand-new vault file with a default "Personal" vault.
    /// Returns the unlocked session and the freshly generated Secret Key, which the
    /// caller must show to the user (Emergency Kit) and store in the OS keychain.
    pub fn create(path: impl AsRef<Path>, master_password: &str, kdf: KdfParams) -> Result<(Session, SecretKey)> {
        let path = path.as_ref();
        if path.exists() {
            return Err(Error::AlreadyExists);
        }
        if master_password.chars().count() < MIN_MASTER_PASSWORD_LEN {
            return Err(Error::InvalidParams("master password is too short".into()));
        }
        kdf.validate()?;

        let conn = Connection::open(path)?;
        init_schema(&conn)?;

        let account_id = Uuid::new_v4();
        let salt: [u8; SALT_LEN] = crypto::random_array()?;
        let secret_key = SecretKey::generate()?;
        let account_key = Key::generate()?;
        let kek = crypto::derive_kek(master_password, secret_key.as_bytes(), &salt, kdf)?;
        let wrapped = crypto::seal(&kek, &aad_account_key(&account_id), account_key.as_bytes())?;

        let tx = conn.unchecked_transaction()?;
        set_meta(&tx, "format_version", &FORMAT_VERSION.to_le_bytes())?;
        set_meta(&tx, "account_id", account_id.as_bytes())?;
        set_meta(&tx, "kdf", &serde_json::to_vec(&kdf)?)?;
        set_meta(&tx, "salt", &salt)?;
        set_meta(&tx, "wrapped_account_key", &wrapped)?;
        set_meta(&tx, "revision", &0i64.to_le_bytes())?;
        set_meta(&tx, "manifest_format", &MANIFEST_FORMAT.to_le_bytes())?;
        tx.commit()?;

        let file = VaultFile { conn, account_id, kdf, salt };
        let mut session = Session { file, account_key, vault_keys: HashMap::new(), tampered: false, travel_hidden: Default::default() };
        session.create_vault(VaultData { name: "Personal".into(), icon: None, safe_for_travel: true, group: None })?;
        Ok((session, secret_key))
    }

    /// Opens an existing vault file in the locked state.
    pub fn open(path: impl AsRef<Path>) -> Result<VaultFile> {
        let path = path.as_ref();
        if !path.exists() {
            return Err(Error::NotFound(path.display().to_string()));
        }
        let conn = Connection::open(path)?;
        configure(&conn)?;
        verify_schema(&conn)?;
        migrate(&conn)?;

        let version = u32::from_le_bytes(get_meta(&conn, "format_version")?.try_into().map_err(|_| Error::Integrity)?);
        if version != FORMAT_VERSION {
            return Err(Error::UnsupportedVersion(version));
        }
        let account_id = Uuid::from_slice(&get_meta(&conn, "account_id")?).map_err(|_| Error::Integrity)?;
        let kdf: KdfParams = serde_json::from_slice(&get_meta(&conn, "kdf")?)?;
        kdf.validate()?; // refuse downgraded KDF headers
        let salt: [u8; SALT_LEN] = get_meta(&conn, "salt")?.try_into().map_err(|_| Error::Integrity)?;
        Ok(VaultFile { conn, account_id, kdf, salt })
    }

    pub fn account_id(&self) -> Uuid {
        self.account_id
    }

    pub fn kdf_params(&self) -> KdfParams {
        self.kdf
    }

    /// Unlocks with master password + Secret Key. On failure, re-open the file to retry.
    pub fn unlock(self, master_password: &str, secret_key: &SecretKey) -> Result<Session> {
        let kek = crypto::derive_kek(master_password, secret_key.as_bytes(), &self.salt, self.kdf)?;
        let wrapped = get_meta(&self.conn, "wrapped_account_key")?;
        let raw = crypto::open(&kek, &aad_account_key(&self.account_id), &wrapped)
            .map_err(|_| Error::InvalidCredentials)?;
        Session::from_parts(self, Key::from_slice(&raw)?)
    }

    /// Unlocks with a device-bound quick-unlock key (Windows Hello) and the blob made
    /// by [`Session::seal_quick_unlock`]. Refused when the blob is older than
    /// `max_age_secs` (the master password must be typed again periodically) or was
    /// made for another account.
    pub fn unlock_quick(self, device_key: &[u8; 32], blob: &[u8], max_age_secs: i64) -> Result<Session> {
        let key = Key::from_bytes(*device_key);
        let pt = crypto::open(&key, &aad_quick_unlock(&self.account_id), blob).map_err(|_| Error::InvalidCredentials)?;
        if pt.len() != 8 + crypto::KEY_LEN {
            return Err(Error::Integrity);
        }
        let made = i64::from_le_bytes(pt[..8].try_into().map_err(|_| Error::Integrity)?);
        let now = now_unix();
        if made > now + 300 || now - made > max_age_secs {
            return Err(Error::InvalidCredentials);
        }
        // After a key rotation the old Account Key no longer opens the vault keys, so
        // `from_parts` fails and the caller falls back to the master password.
        Session::from_parts(self, Key::from_slice(&pt[8..])?).map_err(|_| Error::InvalidCredentials)
    }
}

pub(crate) fn aad_quick_unlock(account: &Uuid) -> Vec<u8> {
    format!("op/v1/quick-unlock|{account}").into_bytes()
}

/// An **unlocked** vault. Holds the Account Key and Vault Keys in memory; all of them are
/// zeroized when the session is dropped or [`Session::lock`]ed.
pub struct Session {
    pub(crate) file: VaultFile,
    pub(crate) account_key: Key,
    pub(crate) vault_keys: HashMap<Uuid, Key>,
    /// Set at unlock when the integrity manifest did not match (rows were deleted,
    /// rolled back or injected outside the app).
    tampered: bool,
    /// Vaults removed from this device by Travel Mode: sync must not bring them back.
    pub(crate) travel_hidden: std::collections::HashSet<Uuid>,
}

impl Session {
    /// Builds a session from an unwrapped Account Key (after unlock or recovery).
    pub(crate) fn from_parts(file: VaultFile, account_key: Key) -> Result<Session> {
        let mut session = Session { file, account_key, vault_keys: HashMap::new(), tampered: false, travel_hidden: Default::default() };
        session.load_vault_keys()?;
        session.check_manifest()?;
        session.load_travel_state()?;
        Ok(session)
    }

    pub fn account_id(&self) -> Uuid {
        self.file.account_id
    }

    /// Wipes all keys from memory and returns the locked file handle.
    pub fn lock(self) -> VaultFile {
        let Session { file, account_key, vault_keys, .. } = self;
        drop(account_key);
        drop(vault_keys);
        file
    }

    pub(crate) fn conn(&self) -> &Connection {
        &self.file.conn
    }

    pub(crate) fn next_revision(&self) -> Result<i64> {
        let cur = i64::from_le_bytes(get_meta(self.conn(), "revision")?.try_into().map_err(|_| Error::Integrity)?);
        let next = cur + 1;
        set_meta(self.conn(), "revision", &next.to_le_bytes())?;
        Ok(next)
    }

    /// Next value of this device's hybrid logical clock: milliseconds since the epoch
    /// in the high bits, a counter in the low 16, and never behind any version seen
    /// from another device. Orders writes across devices for sync.
    pub(crate) fn next_version(&self) -> Result<i64> {
        let ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64);
        let cur = self.clock()?;
        let next = (ms << 16).max(cur + 1);
        set_meta(self.conn(), "clock", &next.to_le_bytes())?;
        Ok(next)
    }

    pub(crate) fn clock(&self) -> Result<i64> {
        match get_meta(self.conn(), "clock") {
            Ok(b) => Ok(i64::from_le_bytes(b.try_into().map_err(|_| Error::Integrity)?)),
            Err(Error::NotFound(_)) => Ok(0),
            Err(e) => Err(e),
        }
    }

    /// Highest revision written to this file (used by sync).
    pub fn revision(&self) -> Result<i64> {
        Ok(i64::from_le_bytes(get_meta(self.conn(), "revision")?.try_into().map_err(|_| Error::Integrity)?))
    }

    fn load_vault_keys(&mut self) -> Result<()> {
        let mut stmt = self.file.conn.prepare("SELECT id, wrapped_key FROM vaults WHERE deleted = 0")?;
        let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, Vec<u8>>(1)?)))?;
        let mut keys = HashMap::new();
        for row in rows {
            let (id, wrapped) = row?;
            let id = parse_uuid(&id)?;
            let raw = crypto::open(&self.account_key, &aad_vault_key(&id), &wrapped)?;
            keys.insert(id, Key::from_slice(&raw)?);
        }
        drop(stmt);
        self.vault_keys = keys;
        Ok(())
    }

    pub(crate) fn vault_key(&self, vault_id: &Uuid) -> Result<&Key> {
        self.vault_keys.get(vault_id).ok_or_else(|| Error::NotFound(format!("vault {vault_id}")))
    }

    // ---------------------------------------------------------------- vaults

    pub fn create_vault(&mut self, data: VaultData) -> Result<Vault> {
        let id = Uuid::new_v4();
        let key = Key::generate()?;
        let wrapped = crypto::seal(&self.account_key, &aad_vault_key(&id), key.as_bytes())?;
        let blob = crypto::seal(&key, &aad_vault(&id), &padded_json(&data)?)?;
        let now = now_unix();
        let tx = self.conn().unchecked_transaction()?;
        let rev = self.next_revision()?;
        let ver = self.next_version()?;
        tx.execute(
            "INSERT INTO vaults(id, wrapped_key, data, created_at, updated_at, revision, version) VALUES (?1, ?2, ?3, ?4, ?4, ?5, ?6)",
            params![id.to_string(), wrapped, blob, now, rev, ver],
        )?;
        self.update_manifest()?;
        tx.commit()?;
        self.vault_keys.insert(id, key);
        Ok(Vault { id, created_at: now, updated_at: now, revision: rev, data })
    }

    pub fn list_vaults(&self) -> Result<Vec<Vault>> {
        let mut stmt = self
            .conn()
            .prepare("SELECT id, data, created_at, updated_at, revision FROM vaults WHERE deleted = 0 ORDER BY created_at")?;
        let rows = stmt.query_map([], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, Vec<u8>>(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
        })?;
        let mut out = Vec::new();
        for row in rows {
            let (id, blob, created_at, updated_at, revision) = row?;
            let id = parse_uuid(&id)?;
            let pt = crypto::open(self.vault_key(&id)?, &aad_vault(&id), &blob)?;
            out.push(Vault { id, created_at, updated_at, revision, data: serde_json::from_slice(&pt)? });
        }
        Ok(out)
    }

    pub fn update_vault(&mut self, id: Uuid, data: VaultData) -> Result<()> {
        let blob = crypto::seal(self.vault_key(&id)?, &aad_vault(&id), &padded_json(&data)?)?;
        let tx = self.conn().unchecked_transaction()?;
        let rev = self.next_revision()?;
        let ver = self.next_version()?;
        let n = tx.execute(
            "UPDATE vaults SET data = ?2, updated_at = ?3, revision = ?4, version = ?5 WHERE id = ?1 AND deleted = 0",
            params![id.to_string(), blob, now_unix(), rev, ver],
        )?;
        if n == 0 {
            return Err(Error::NotFound(format!("vault {id}")));
        }
        self.update_manifest()?;
        tx.commit()?;
        Ok(())
    }

    /// Deletes a vault and all its items. Rows become tombstones (no ciphertext kept)
    /// so the deletion can be propagated by sync.
    pub fn delete_vault(&mut self, id: Uuid) -> Result<()> {
        self.vault_key(&id)?;
        let files: Vec<Uuid> = self.list_items(Some(id))?.iter().flat_map(|i| i.data.attachments.iter().map(|a| a.id)).collect();
        let tx = self.conn().unchecked_transaction()?;
        self.tombstone_files(&files)?;
        let rev = self.next_revision()?;
        let ver = self.next_version()?;
        let now = now_unix();
        tx.execute(
            "UPDATE items SET data = x'', deleted = 1, updated_at = ?2, revision = ?3, version = ?4 WHERE vault_id = ?1 AND deleted = 0",
            params![id.to_string(), now, rev, ver],
        )?;
        tx.execute(
            "UPDATE vaults SET data = x'', wrapped_key = x'', deleted = 1, updated_at = ?2, revision = ?3, version = ?4 WHERE id = ?1",
            params![id.to_string(), now, rev, ver],
        )?;
        self.update_manifest()?;
        tx.commit()?;
        self.vault_keys.remove(&id);
        Ok(())
    }

    // ----------------------------------------------------------------- items

    pub fn create_item(&mut self, vault_id: Uuid, data: ItemData) -> Result<Item> {
        let tx = self.conn().unchecked_transaction()?;
        let item = self.insert_item(vault_id, data)?;
        self.update_manifest()?;
        tx.commit()?;
        Ok(item)
    }

    /// Inserts many items atomically (all or nothing) with a single integrity
    /// manifest update, so large imports stay linear instead of quadratic.
    pub fn create_items(&mut self, items: Vec<(Uuid, ItemData)>) -> Result<usize> {
        let n = items.len();
        let tx = self.conn().unchecked_transaction()?;
        for (vault_id, data) in items {
            self.insert_item(vault_id, data)?;
        }
        self.update_manifest()?;
        tx.commit()?;
        Ok(n)
    }

    /// Encrypts and inserts one item. The caller owns the transaction and the manifest.
    pub(crate) fn insert_item(&self, vault_id: Uuid, mut data: ItemData) -> Result<Item> {
        let id = Uuid::new_v4();
        let now = now_unix();
        if data.password.as_deref().is_some_and(|p| !p.is_empty()) && data.password_changed_at.is_none() {
            data.password_changed_at = Some(now);
        }
        let blob = crypto::seal(self.vault_key(&vault_id)?, &aad_item(&vault_id, &id), &padded_json(&data)?)?;
        let rev = self.next_revision()?;
        let ver = self.next_version()?;
        self.conn().execute(
            "INSERT INTO items(id, vault_id, data, created_at, updated_at, revision, version) VALUES (?1, ?2, ?3, ?4, ?4, ?5, ?6)",
            params![id.to_string(), vault_id.to_string(), blob, now, rev, ver],
        )?;
        Ok(Item { id, vault_id, created_at: now, updated_at: now, revision: rev, data })
    }

    pub fn get_item(&self, id: Uuid) -> Result<Item> {
        let row = self
            .conn()
            .query_row(
                "SELECT vault_id, data, created_at, updated_at, revision FROM items WHERE id = ?1 AND deleted = 0",
                [id.to_string()],
                |r| Ok((r.get::<_, String>(0)?, r.get::<_, Vec<u8>>(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
            )
            .optional()?
            .ok_or_else(|| Error::NotFound(format!("item {id}")))?;
        self.decrypt_item(id, row)
    }

    fn decrypt_item(&self, id: Uuid, (vault_id, blob, created_at, updated_at, revision): (String, Vec<u8>, i64, i64, i64)) -> Result<Item> {
        let vault_id = parse_uuid(&vault_id)?;
        let pt = crypto::open(self.vault_key(&vault_id)?, &aad_item(&vault_id, &id), &blob)?;
        Ok(Item { id, vault_id, created_at, updated_at, revision, data: serde_json::from_slice(&pt)? })
    }

    /// Lists (and decrypts) all live items, optionally restricted to one vault.
    pub fn list_items(&self, vault_id: Option<Uuid>) -> Result<Vec<Item>> {
        let mut stmt = self.conn().prepare(
            "SELECT id, vault_id, data, created_at, updated_at, revision FROM items
             WHERE deleted = 0 AND (?1 IS NULL OR vault_id = ?1) ORDER BY updated_at DESC",
        )?;
        let rows = stmt.query_map([vault_id.map(|v| v.to_string())], |r| {
            Ok((r.get::<_, String>(0)?, (r.get::<_, String>(1)?, r.get::<_, Vec<u8>>(2)?, r.get(3)?, r.get(4)?, r.get(5)?)))
        })?;
        let mut out = Vec::new();
        for row in rows {
            let (id, rest) = row?;
            out.push(self.decrypt_item(parse_uuid(&id)?, rest)?);
        }
        Ok(out)
    }

    /// Replaces an item's contents. If the password changed, the old one is pushed to
    /// the password history automatically.
    pub fn update_item(&mut self, id: Uuid, mut data: ItemData) -> Result<Item> {
        let old = self.get_item(id)?;
        let now = now_unix();
        data.password_history = old.data.password_history.clone();
        data.password_changed_at = old.data.password_changed_at;
        // Attachments and passkeys change only through their own methods (the UI only
        // ever sees redacted copies of them).
        data.attachments = old.data.attachments.clone();
        data.passkey = old.data.passkey.clone();
        if old.data.password != data.password {
            if let Some(prev) = old.data.password.clone().filter(|p| !p.is_empty()) {
                data.password_history.insert(0, PasswordHistoryEntry { password: prev, changed_at: now });
                data.password_history.truncate(MAX_PASSWORD_HISTORY);
            }
            data.password_changed_at = Some(now);
        }
        self.write_item(id, old.vault_id, old.vault_id, old.created_at, data)
    }

    /// Moves an item to another vault (re-encrypts it under the destination vault key).
    pub fn move_item(&mut self, id: Uuid, to_vault: Uuid) -> Result<Item> {
        let old = self.get_item(id)?;
        self.vault_key(&to_vault)?;
        self.write_item(id, old.vault_id, to_vault, old.created_at, old.data.clone())
    }

    /// Re-encrypts `item` with new contents in its vault; the caller owns the
    /// transaction and the manifest.
    pub(crate) fn write_item_in_tx(&self, item: &Item, data: ItemData) -> Result<Item> {
        let (id, vault) = (item.id, item.vault_id);
        let blob = crypto::seal(self.vault_key(&vault)?, &aad_item(&vault, &id), &padded_json(&data)?)?;
        let now = now_unix();
        let rev = self.next_revision()?;
        let ver = self.next_version()?;
        self.conn().execute(
            "UPDATE items SET data = ?2, updated_at = ?3, revision = ?4, version = ?5 WHERE id = ?1 AND deleted = 0",
            params![id.to_string(), blob, now, rev, ver],
        )?;
        Ok(Item { id, vault_id: vault, created_at: item.created_at, updated_at: now, revision: rev, data })
    }

    fn write_item(&mut self, id: Uuid, from_vault: Uuid, to_vault: Uuid, created_at: i64, data: ItemData) -> Result<Item> {
        let blob = crypto::seal(self.vault_key(&to_vault)?, &aad_item(&to_vault, &id), &padded_json(&data)?)?;
        let now = now_unix();
        let tx = self.conn().unchecked_transaction()?;
        let rev = self.next_revision()?;
        let ver = self.next_version()?;
        tx.execute(
            "UPDATE items SET vault_id = ?3, data = ?4, updated_at = ?5, revision = ?6, version = ?7 WHERE id = ?1 AND vault_id = ?2 AND deleted = 0",
            params![id.to_string(), from_vault.to_string(), to_vault.to_string(), blob, now, rev, ver],
        )?;
        self.update_manifest()?;
        tx.commit()?;
        Ok(Item { id, vault_id: to_vault, created_at, updated_at: now, revision: rev, data })
    }

    pub fn delete_item(&mut self, id: Uuid) -> Result<()> {
        let files: Vec<Uuid> = self.get_item(id).map(|i| i.data.attachments.iter().map(|a| a.id).collect()).unwrap_or_default();
        let tx = self.conn().unchecked_transaction()?;
        self.tombstone_files(&files)?;
        let rev = self.next_revision()?;
        let ver = self.next_version()?;
        let n = tx.execute(
            "UPDATE items SET data = x'', deleted = 1, updated_at = ?2, revision = ?3, version = ?4 WHERE id = ?1 AND deleted = 0",
            params![id.to_string(), now_unix(), rev, ver],
        )?;
        if n == 0 {
            return Err(Error::NotFound(format!("item {id}")));
        }
        self.update_manifest()?;
        tx.commit()?;
        Ok(())
    }

    // --------------------------------------------------------- quick unlock

    /// Wraps the Account Key (plus the current time) under a device-bound key, for
    /// Windows Hello unlock. The blob never leaves this computer.
    pub fn seal_quick_unlock(&self, device_key: &[u8; 32]) -> Result<Vec<u8>> {
        let mut pt = Zeroizing::new(Vec::with_capacity(8 + crypto::KEY_LEN));
        pt.extend_from_slice(&now_unix().to_le_bytes());
        pt.extend_from_slice(self.account_key.as_bytes());
        crypto::seal(&Key::from_bytes(*device_key), &aad_quick_unlock(&self.file.account_id), &pt)
    }

    // ------------------------------------------------------------ integrity

    /// HMAC over every row (ids, revisions, deletion flags and ciphertext) keyed with
    /// a sub-key of the Account Key. Detects rows deleted, rolled back to an older
    /// version, resurrected or injected by someone editing the file directly; AEAD
    /// alone only protects each row individually.
    fn compute_manifest(&self) -> Result<Vec<u8>> {
        self.compute_manifest_format(MANIFEST_FORMAT)
    }

    fn compute_manifest_format(&self, format: u32) -> Result<Vec<u8>> {
        let ver = if format >= 2 { "version" } else { "0" };
        let key = crypto::derive_subkey(&self.account_key, "op/v1/manifest")?;
        let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(key.as_bytes()).map_err(|_| Error::Integrity)?;
        mac.update(b"op/v1/manifest\n");
        mac.update(&get_meta(self.conn(), "revision")?);
        let mut stmt = self.conn().prepare(&format!("SELECT id, revision, deleted, wrapped_key, data, {ver} FROM vaults ORDER BY id"))?;
        let mut rows = stmt.query([])?;
        while let Some(r) = rows.next()? {
            mac.update(b"v");
            for blob in [r.get::<_, String>(0)?.into_bytes(), r.get::<_, i64>(1)?.to_le_bytes().to_vec(), r.get::<_, i64>(2)?.to_le_bytes().to_vec(), r.get::<_, Vec<u8>>(3)?, r.get::<_, Vec<u8>>(4)?] {
                mac.update(&(blob.len() as u64).to_le_bytes());
                mac.update(&blob);
            }
            if format >= 2 {
                mac.update(&r.get::<_, i64>(5)?.to_le_bytes());
            }
        }
        drop(rows);
        let mut stmt = self.conn().prepare(&format!("SELECT id, vault_id, revision, deleted, data, {ver} FROM items ORDER BY id"))?;
        let mut rows = stmt.query([])?;
        while let Some(r) = rows.next()? {
            mac.update(b"i");
            for blob in [r.get::<_, String>(0)?.into_bytes(), r.get::<_, String>(1)?.into_bytes(), r.get::<_, i64>(2)?.to_le_bytes().to_vec(), r.get::<_, i64>(3)?.to_le_bytes().to_vec(), r.get::<_, Vec<u8>>(4)?] {
                mac.update(&(blob.len() as u64).to_le_bytes());
                mac.update(&blob);
            }
            if format >= 2 {
                mac.update(&r.get::<_, i64>(5)?.to_le_bytes());
            }
        }
        drop(rows);
        if format >= 3 {
            let mut stmt = self.conn().prepare("SELECT id, revision, deleted, data, version FROM files ORDER BY id")?;
            let mut rows = stmt.query([])?;
            while let Some(r) = rows.next()? {
                mac.update(b"f");
                for blob in [r.get::<_, String>(0)?.into_bytes(), r.get::<_, i64>(1)?.to_le_bytes().to_vec(), r.get::<_, i64>(2)?.to_le_bytes().to_vec(), r.get::<_, Vec<u8>>(3)?, r.get::<_, i64>(4)?.to_le_bytes().to_vec()] {
                    mac.update(&(blob.len() as u64).to_le_bytes());
                    mac.update(&blob);
                }
            }
        }
        Ok(mac.finalize().into_bytes().to_vec())
    }

    pub(crate) fn update_manifest(&self) -> Result<()> {
        let m = self.compute_manifest()?;
        set_meta(self.conn(), "manifest", &m)
    }

    fn check_manifest(&mut self) -> Result<()> {
        let format = match get_meta(self.conn(), "manifest_format") {
            Ok(b) => u32::from_le_bytes(b.try_into().map_err(|_| Error::Integrity)?),
            Err(Error::NotFound(_)) => 1,
            Err(e) => return Err(e),
        };
        let expected = self.compute_manifest_format(format)?;
        match get_meta(self.conn(), "manifest") {
            Ok(stored) => self.tampered = !crypto::ct_eq(&stored, &expected),
            // Files written before the manifest existed: adopt the current state.
            Err(Error::NotFound(_)) => set_meta(self.conn(), "manifest", &expected)?,
            Err(e) => return Err(e),
        }
        // Upgrade an older (but intact) manifest to the current format.
        if format < MANIFEST_FORMAT && !self.tampered {
            let tx = self.conn().unchecked_transaction()?;
            set_meta(&tx, "manifest_format", &MANIFEST_FORMAT.to_le_bytes())?;
            self.update_manifest()?;
            tx.commit()?;
        }
        Ok(())
    }

    /// True if the vault file was modified outside OpenPassword since the last write.
    pub fn integrity_warning(&self) -> bool {
        self.tampered
    }

    /// Accepts the current contents as the new trusted state (after the user reviewed
    /// an integrity warning).
    pub fn acknowledge_integrity(&mut self) -> Result<()> {
        set_meta(self.conn(), "manifest_format", &MANIFEST_FORMAT.to_le_bytes())?;
        self.update_manifest()?;
        self.tampered = false;
        Ok(())
    }

    // ------------------------------------------------------------- settings

    /// Application settings stored encrypted inside the vault (so security options
    /// such as auto-lock cannot be weakened by editing a plain-text file).
    pub fn settings_blob(&self) -> Result<Option<Zeroizing<Vec<u8>>>> {
        match get_meta(self.conn(), "settings") {
            Ok(blob) => Ok(Some(crypto::open(&self.account_key, &aad_settings(&self.file.account_id), &blob)?)),
            Err(Error::NotFound(_)) => Ok(None),
            Err(e) => Err(e),
        }
    }

    pub fn set_settings_blob(&self, plaintext: &[u8]) -> Result<()> {
        let blob = crypto::seal(&self.account_key, &aad_settings(&self.file.account_id), plaintext)?;
        set_meta(self.conn(), "settings", &blob)
    }

    // --------------------------------------------------------- private cache

    /// Encrypted cache entry (e.g. the last Watchtower results). Not covered by the
    /// integrity manifest and not synced; dropped when the keys are rotated.
    pub fn cache_blob(&self, name: &str) -> Result<Option<Zeroizing<Vec<u8>>>> {
        match get_meta(self.conn(), &format!("cache:{name}")) {
            Ok(blob) => Ok(Some(crypto::open(&self.account_key, &aad_cache(&self.file.account_id, name), &blob)?)),
            Err(Error::NotFound(_)) => Ok(None),
            Err(e) => Err(e),
        }
    }

    pub fn set_cache_blob(&self, name: &str, plaintext: &[u8]) -> Result<()> {
        let blob = crypto::seal(&self.account_key, &aad_cache(&self.file.account_id, name), plaintext)?;
        set_meta(self.conn(), &format!("cache:{name}"), &blob)
    }

    // ---------------------------------------------------------- icon cache

    /// Row key for a cached site icon: a keyed hash, so the database does not reveal
    /// which websites the user has accounts on.
    fn icon_key(&self, host: &str) -> Result<String> {
        let key = crypto::derive_subkey(&self.account_key, "op/v1/icon-index")?;
        let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(key.as_bytes()).map_err(|_| Error::Integrity)?;
        mac.update(host.as_bytes());
        Ok(format!("icon:{}", data_encoding::HEXLOWER.encode(&mac.finalize().into_bytes())))
    }

    /// Cached (encrypted) icon for `host`, as stored by [`Session::set_icon`].
    pub fn icon(&self, host: &str) -> Result<Option<Zeroizing<Vec<u8>>>> {
        match get_meta(self.conn(), &self.icon_key(host)?) {
            Ok(blob) => Ok(Some(crypto::open(&self.account_key, &aad_icon(&self.file.account_id, host), &blob)?)),
            Err(Error::NotFound(_)) => Ok(None),
            Err(e) => Err(e),
        }
    }

    /// Stores an opaque icon record for `host`, encrypted with the account key.
    /// Icons are a cache: they are not covered by the integrity manifest.
    pub fn set_icon(&self, host: &str, record: &[u8]) -> Result<()> {
        let blob = crypto::seal(&self.account_key, &aad_icon(&self.file.account_id, host), record)?;
        set_meta(self.conn(), &self.icon_key(host)?, &blob)
    }

    // -------------------------------------------------------------- backup

    /// Writes a consistent snapshot of the vault file to `dest` (must not exist).
    /// The backup stays encrypted and opens with the master password + Secret Key
    /// that were current when it was taken.
    pub fn backup_to(&self, dest: impl AsRef<Path>) -> Result<()> {
        let dest = dest.as_ref();
        if dest.exists() {
            return Err(Error::AlreadyExists);
        }
        let dest_str = dest.to_str().ok_or_else(|| Error::InvalidParams("non UTF-8 path".into()))?;
        self.conn().execute("VACUUM INTO ?1", [dest_str])?;
        Ok(())
    }

    // -------------------------------------------------------------- account

    /// Re-checks the credentials against the open session (used before sensitive
    /// actions such as revealing the Secret Key or exporting).
    pub fn verify_credentials(&self, password: &str, secret_key: &SecretKey) -> Result<()> {
        let f = &self.file;
        let kek = crypto::derive_kek(password, secret_key.as_bytes(), &f.salt, f.kdf)?;
        let wrapped = get_meta(&f.conn, "wrapped_account_key")?;
        let raw = crypto::open(&kek, &aad_account_key(&f.account_id), &wrapped)
            .map_err(|_| Error::InvalidCredentials)?;
        if !crypto::ct_eq(&raw, self.account_key.as_bytes()) {
            return Err(Error::InvalidCredentials);
        }
        Ok(())
    }

    /// Changes the master password. Requires the current credentials again so an
    /// unattended unlocked session cannot be used to take over the vault.
    pub fn change_master_password(&mut self, current: &str, new: &str, secret_key: &SecretKey) -> Result<()> {
        if new.chars().count() < MIN_MASTER_PASSWORD_LEN {
            return Err(Error::InvalidParams("master password is too short".into()));
        }
        self.verify_credentials(current, secret_key)?;
        let f = &self.file;

        let new_salt: [u8; SALT_LEN] = crypto::random_array()?;
        let kdf = KdfParams::DEFAULT.max_with(f.kdf);
        let new_kek = crypto::derive_kek(new, secret_key.as_bytes(), &new_salt, kdf)?;
        let new_wrapped = crypto::seal(&new_kek, &aad_account_key(&f.account_id), self.account_key.as_bytes())?;

        let tx = f.conn.unchecked_transaction()?;
        set_meta(&tx, "salt", &new_salt)?;
        set_meta(&tx, "kdf", &serde_json::to_vec(&kdf)?)?;
        set_meta(&tx, "wrapped_account_key", &new_wrapped)?;
        // Other devices adopt the new password through sync.
        let hv = self.next_version()?;
        set_meta(&tx, "header_version", &hv.to_le_bytes())?;
        self.update_manifest()?;
        tx.commit()?;
        self.file.salt = new_salt;
        self.file.kdf = kdf;
        Ok(())
    }
}

impl KdfParams {
    /// Component-wise maximum: never lowers the cost of an existing vault.
    pub fn max_with(self, other: KdfParams) -> KdfParams {
        KdfParams {
            m_cost: self.m_cost.max(other.m_cost),
            t_cost: self.t_cost.max(other.t_cost),
            p_cost: self.p_cost.max(other.p_cost),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meta_u32(conn: &Connection, key: &str) -> Option<u32> {
        get_meta(conn, key).ok().map(|b| u32::from_le_bytes(b.try_into().unwrap()))
    }

    /// Turns a freshly created file into what the first release wrote: no `version`
    /// columns, no clock, and a format-1 manifest.
    fn downgrade_to_v1(path: &Path, item_title: &str) -> SecretKey {
        let (mut s, sk) = VaultFile::create(path, "correct horse battery", KdfParams::MINIMUM).unwrap();
        let vault = s.list_vaults().unwrap()[0].id;
        let mut d = ItemData::default();
        d.title = item_title.into();
        d.password = Some("hunter2-hunter2".into());
        s.create_item(vault, d).unwrap();
        let old_manifest = s.compute_manifest_format(1).unwrap();
        set_meta(s.conn(), "manifest", &old_manifest).unwrap();
        s.conn().execute("DELETE FROM meta WHERE key IN ('manifest_format', 'clock')", []).unwrap();
        drop(s.lock());

        let raw = Connection::open(path).unwrap();
        raw.execute_batch("ALTER TABLE vaults DROP COLUMN version; ALTER TABLE items DROP COLUMN version; DROP TABLE files;").unwrap();
        sk
    }

    #[test]
    fn first_release_files_migrate_without_warning() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("old.opvault");
        let sk = downgrade_to_v1(&path, "Old login");

        let s = VaultFile::open(&path).unwrap().unlock("correct horse battery", &sk).unwrap();
        assert!(!s.integrity_warning(), "an intact old file must not look tampered");
        assert_eq!(meta_u32(s.conn(), "manifest_format"), Some(MANIFEST_FORMAT));
        let items = s.list_items(None).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].data.title, "Old login");
        let zero: i64 = s.conn().query_row("SELECT COUNT(*) FROM items WHERE version = 0", [], |r| r.get(0)).unwrap();
        assert_eq!(zero, 0, "migrated rows get a sync version");
        drop(s.lock());

        // After the upgrade the manifest covers versions: rolling one back is detected.
        let raw = Connection::open(&path).unwrap();
        raw.execute("UPDATE items SET version = version - 1", []).unwrap();
        drop(raw);
        let s = VaultFile::open(&path).unwrap().unlock("correct horse battery", &sk).unwrap();
        assert!(s.integrity_warning());
    }

    #[test]
    fn tampered_old_files_are_not_silently_upgraded() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("old.opvault");
        let sk = downgrade_to_v1(&path, "Old login");
        let raw = Connection::open(&path).unwrap();
        raw.execute("UPDATE items SET revision = revision + 7", []).unwrap();
        drop(raw);

        let s = VaultFile::open(&path).unwrap().unlock("correct horse battery", &sk).unwrap();
        assert!(s.integrity_warning());
        assert_eq!(meta_u32(s.conn(), "manifest_format"), None, "format stays old until the user reviews it");
    }

    #[test]
    fn quick_unlock_roundtrip_and_limits() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("v.opvault");
        let (s, _) = VaultFile::create(&path, "correct horse battery", KdfParams::MINIMUM).unwrap();
        let key = [7u8; 32];
        let blob = s.seal_quick_unlock(&key).unwrap();
        drop(s.lock());

        let s = VaultFile::open(&path).unwrap().unlock_quick(&key, &blob, 3600).unwrap();
        assert_eq!(s.list_vaults().unwrap().len(), 1);
        drop(s.lock());
        // Wrong device key.
        assert!(matches!(VaultFile::open(&path).unwrap().unlock_quick(&[8u8; 32], &blob, 3600), Err(Error::InvalidCredentials)));
        // Too old (max age -1 s means "already expired").
        assert!(matches!(VaultFile::open(&path).unwrap().unlock_quick(&key, &blob, -1), Err(Error::InvalidCredentials)));
        // A blob made for another account is rejected (AAD binds the account id).
        let (other, _) = VaultFile::create(dir.path().join("o.opvault"), "correct horse battery", KdfParams::MINIMUM).unwrap();
        let foreign = other.seal_quick_unlock(&key).unwrap();
        assert!(VaultFile::open(&path).unwrap().unlock_quick(&key, &foreign, 3600).is_err());
    }

    #[test]
    fn item_ciphertext_length_hides_secret_length() {
        let dir = tempfile::tempdir().unwrap();
        let (mut s, _) = VaultFile::create(dir.path().join("v.opvault"), "correct horse battery", KdfParams::MINIMUM).unwrap();
        let vault = s.list_vaults().unwrap()[0].id;
        let mut lens = Vec::new();
        for pw in ["a", "a-much-longer-password-than-the-first-one"] {
            let mut d = ItemData::default();
            d.title = "x".into();
            d.password = Some(pw.into());
            let id = s.create_item(vault, d).unwrap().id;
            let len: i64 = s.conn().query_row("SELECT length(data) FROM items WHERE id = ?1", [id.to_string()], |r| r.get(0)).unwrap();
            lens.push(len);
        }
        assert_eq!(lens[0], lens[1]);
    }
}
