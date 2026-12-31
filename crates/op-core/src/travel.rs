//! Travel Mode: physically removes the vaults that are not marked "safe for travel"
//! from this device, so that someone who forces you to unlock it (at a border, for
//! example) finds nothing of them, not even their names.
//!
//! ```text
//! enable:  rows of hidden vaults ──► capsule = XChaCha20-Poly1305(CK, AAD "op/v1/travel|<account>",
//!                                              [SyncRecord…] each one HMAC'd with the Account Key)
//!          CK = HKDF-SHA256(salt = account id, ikm = return code, "openpassword/v1/travel")
//!          return code = 160 random bits, shown once as OPT-XXXX-…; never stored
//!          the rows are then DELETEd (no tombstones, so other devices keep them),
//!          the file is VACUUMed (secure_delete overwrites the freed pages) and caches
//!          that could mention hidden items (icons, Watchtower results) are dropped.
//! disable: capsule + return code ──► rows re-applied through the normal sync checks;
//!          or, without the capsule, the rows simply come back from another device of
//!          the account on the next sync.
//! ```
//!
//! While Travel Mode is on, sync skips every record of a hidden vault, so a paired
//! device cannot bring them back by accident. The master password alone opens neither
//! the capsule nor anything else hidden: the return code is needed (or another device).
//! Key rotation is refused meanwhile, because the capsule is bound to the current keys.

use std::collections::HashSet;

use data_encoding::BASE32_NOPAD;
use rusqlite::params;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

use crate::crypto::{self, Key};
use crate::error::{Error, Result};
use crate::now_unix;
use crate::store::{Session, parse_uuid};
use crate::sync::{ApplyStats, RecordKind, SyncRecord};

const PREFIX: &str = "OPT";
const LEN: usize = 20;
const STATE: &str = "travel";

/// The code that opens a Travel Mode capsule. Shown once; never stored.
#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct TravelCode([u8; LEN]);

impl TravelCode {
    fn generate() -> Result<Self> {
        Ok(TravelCode(crypto::random_array()?))
    }

    /// `OPT-XXXX-XXXX-XXXX-XXXX-XXXX-XXXX-XXXX-XXXX`
    pub fn display(&self) -> Zeroizing<String> {
        let enc = Zeroizing::new(BASE32_NOPAD.encode(&self.0));
        let groups: Vec<&str> = (0..8).map(|i| &enc[i * 4..i * 4 + 4]).collect();
        Zeroizing::new(format!("{PREFIX}-{}", groups.join("-")))
    }

    /// Tolerant of case, spaces and dashes.
    pub fn parse(input: &str) -> Result<Self> {
        let cleaned = Zeroizing::new(
            input.chars().filter(|c| !c.is_whitespace() && *c != '-').collect::<String>().to_ascii_uppercase(),
        );
        let body = cleaned.strip_prefix(PREFIX).ok_or(Error::InvalidCredentials)?;
        let bytes = Zeroizing::new(BASE32_NOPAD.decode(body.as_bytes()).map_err(|_| Error::InvalidCredentials)?);
        Ok(TravelCode(bytes.as_slice().try_into().map_err(|_| Error::InvalidCredentials)?))
    }

    fn key(&self, account: &Uuid) -> Result<Key> {
        let hk = hkdf::Hkdf::<sha2::Sha256>::new(Some(account.as_bytes()), &self.0);
        let mut out = Zeroizing::new([0u8; 32]);
        hk.expand(b"openpassword/v1/travel", &mut *out).map_err(|_| Error::Integrity)?;
        Ok(Key::from_bytes(*out))
    }
}

impl std::fmt::Debug for TravelCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("TravelCode(<redacted>)")
    }
}

fn aad(account: &Uuid) -> Vec<u8> {
    format!("op/v1/travel|{account}").into_bytes()
}

/// Persisted (encrypted with the Account Key) while Travel Mode is on.
#[derive(Serialize, Deserialize, Default)]
struct TravelState {
    since: i64,
    vaults: Vec<Uuid>,
    files: Vec<Uuid>,
}

#[derive(Serialize, Deserialize)]
struct Capsule {
    account: Uuid,
    created: i64,
    records: Vec<SyncRecord>,
}

/// Result of turning Travel Mode on.
pub struct TravelEnabled {
    pub code: TravelCode,
    /// Encrypted capsule with the hidden vaults (store it wherever the user chooses).
    pub capsule: Vec<u8>,
    pub hidden_vaults: usize,
    pub hidden_items: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TravelInfo {
    pub since: i64,
    pub hidden_vaults: usize,
}

impl Session {
    pub fn travel_active(&self) -> bool {
        !self.travel_hidden.is_empty()
    }

    pub fn travel_info(&self) -> Result<Option<TravelInfo>> {
        Ok(self.travel_state()?.map(|s| TravelInfo { since: s.since, hidden_vaults: s.vaults.len() }))
    }

    fn travel_state(&self) -> Result<Option<TravelState>> {
        match self.cache_blob(STATE)? {
            Some(b) => Ok(Some(serde_json::from_slice(&b)?)),
            None => Ok(None),
        }
    }

    pub(crate) fn load_travel_state(&mut self) -> Result<()> {
        self.travel_hidden = match self.travel_state()? {
            Some(s) => s.vaults.into_iter().chain(s.files).collect(),
            None => HashSet::new(),
        };
        Ok(())
    }

    /// True for records of a vault hidden by Travel Mode (sync must not apply them).
    pub(crate) fn travel_skips(&self, r: &SyncRecord) -> bool {
        if self.travel_hidden.is_empty() {
            return false;
        }
        match r.kind {
            RecordKind::Vault | RecordKind::File => self.travel_hidden.contains(&r.id),
            RecordKind::Item => r.vault_id.is_some_and(|v| self.travel_hidden.contains(&v)),
            RecordKind::Header => false,
        }
    }

    /// Turns Travel Mode on: every vault not marked safe for travel is sealed into a
    /// capsule and removed from this device. `keep_caches` lists cache entries that
    /// hold nothing about items and may stay (everything else in the cache, and all
    /// site icons, is dropped).
    pub fn travel_enable(&mut self, keep_caches: &[&str]) -> Result<TravelEnabled> {
        if self.travel_active() {
            return Err(Error::InvalidParams("travel mode is already on".into()));
        }
        let vaults = self.list_vaults()?;
        let hidden: Vec<Uuid> = vaults.iter().filter(|v| !v.data.safe_for_travel).map(|v| v.id).collect();
        if hidden.is_empty() {
            return Err(Error::InvalidParams("no vault to hide".into()));
        }
        if hidden.len() == vaults.len() {
            return Err(Error::InvalidParams("at least one vault must stay".into()));
        }

        // Collect the rows (with tombstones, so nothing resurrects on restore).
        let mut items = Vec::new();
        let mut files = Vec::new();
        for v in &hidden {
            let mut stmt = self.conn().prepare("SELECT id FROM items WHERE vault_id = ?1")?;
            let ids = stmt.query_map([v.to_string()], |r| r.get::<_, String>(0))?.collect::<std::result::Result<Vec<_>, _>>()?;
            for id in ids {
                items.push(parse_uuid(&id)?);
            }
            for item in self.list_items(Some(*v))? {
                files.extend(item.data.attachments.iter().map(|a| a.id));
            }
        }
        let mut records = Vec::new();
        for v in &hidden {
            records.push(self.export_record(RecordKind::Vault, *v)?);
        }
        for i in &items {
            records.push(self.export_record(RecordKind::Item, *i)?);
        }
        for f in &files {
            // An attachment row may be missing (not synced yet): skip it.
            if let Ok(r) = self.export_record(RecordKind::File, *f) {
                records.push(r);
            }
        }
        let account = self.account_id();
        let code = TravelCode::generate()?;
        let json = Zeroizing::new(serde_json::to_vec(&Capsule { account, created: now_unix(), records })?);
        let capsule = crypto::seal(&code.key(&account)?, &aad(&account), &json)?;

        let state = TravelState { since: now_unix(), vaults: hidden.clone(), files: files.clone() };
        let tx = self.conn().unchecked_transaction()?;
        for v in &hidden {
            tx.execute("DELETE FROM items WHERE vault_id = ?1", [v.to_string()])?;
            tx.execute("DELETE FROM vaults WHERE id = ?1", [v.to_string()])?;
        }
        for f in &files {
            tx.execute("DELETE FROM files WHERE id = ?1", [f.to_string()])?;
        }
        // Icons reveal websites and cached reports mention item titles.
        let mut stmt = tx.prepare("SELECT key FROM meta WHERE key LIKE 'icon:%' OR key LIKE 'cache:%'")?;
        let keys = stmt.query_map([], |r| r.get::<_, String>(0))?.collect::<std::result::Result<Vec<_>, _>>()?;
        drop(stmt);
        for k in keys {
            if !keep_caches.iter().any(|c| k == format!("cache:{c}")) {
                tx.execute("DELETE FROM meta WHERE key = ?1", params![k])?;
            }
        }
        self.set_cache_blob(STATE, &serde_json::to_vec(&state)?)?;
        self.update_manifest()?;
        tx.commit()?;
        for v in &hidden {
            self.vault_keys.remove(v);
        }
        self.load_travel_state()?;
        // Rewrite the file so no freed page or WAL frame keeps the old rows.
        self.conn().execute_batch("VACUUM; PRAGMA wal_checkpoint(TRUNCATE);")?;
        Ok(TravelEnabled { code, capsule, hidden_vaults: hidden.len(), hidden_items: items.len() })
    }

    /// Turns Travel Mode off with the capsule and its return code.
    pub fn travel_restore(&mut self, capsule: &[u8], code: &str) -> Result<ApplyStats> {
        if !self.travel_active() {
            return Err(Error::InvalidParams("travel mode is off".into()));
        }
        let account = self.account_id();
        let code = TravelCode::parse(code)?;
        let json = crypto::open(&code.key(&account)?, &aad(&account), capsule).map_err(|_| Error::InvalidCredentials)?;
        let c: Capsule = serde_json::from_slice(&json)?;
        if c.account != account {
            return Err(Error::Integrity);
        }
        let hidden = std::mem::take(&mut self.travel_hidden);
        // Same checks as data from another device (HMAC, decryption, newest wins).
        match self.sync_apply(c.records) {
            Ok(stats) => {
                self.conn().execute("DELETE FROM meta WHERE key = ?1", [format!("cache:{STATE}")])?;
                Ok(stats)
            }
            Err(e) => {
                self.travel_hidden = hidden;
                Err(e)
            }
        }
    }

    /// Turns Travel Mode off without the capsule: the hidden vaults come back from
    /// another device of the account on the next sync.
    pub fn travel_end_from_devices(&mut self) -> Result<()> {
        self.conn().execute("DELETE FROM meta WHERE key = ?1", [format!("cache:{STATE}")])?;
        self.travel_hidden.clear();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_roundtrip() {
        let c = TravelCode::generate().unwrap();
        let shown = c.display();
        assert!(shown.starts_with("OPT-"));
        assert_eq!(TravelCode::parse(&shown.to_lowercase().replace('-', " ")).unwrap().0, c.0);
        assert!(TravelCode::parse("OPR-AAAA").is_err());
    }
}
