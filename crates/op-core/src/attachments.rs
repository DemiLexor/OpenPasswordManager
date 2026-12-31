//! Files attached to items.
//!
//! Each file is encrypted with its **own random 256-bit key** (XChaCha20-Poly1305,
//! AAD = account + file id) and stored as a row of the `files` table; the key and the
//! file name live inside the item, which is itself encrypted with the vault key. So:
//! * the database reveals only a file id, its padded size and timestamps;
//! * moving an item to another vault doesn't re-encrypt its files;
//! * file rows sync like items (HMAC-authenticated, last-writer-wins) and are covered
//!   by the integrity manifest.

use rusqlite::{OptionalExtension, params};
use uuid::Uuid;
use zeroize::Zeroizing;

use crate::crypto::{self, Key};
use crate::error::{Error, Result};
use crate::model::{Attachment, Item};
use crate::{Session, now_unix};

/// Largest file that can be attached (keeps sync messages and memory use bounded).
pub const MAX_ATTACHMENT_BYTES: usize = 25 * 1024 * 1024;
/// Most files per item.
pub const MAX_ATTACHMENTS_PER_ITEM: usize = 50;

pub(crate) fn aad_file(account: &Uuid, file: &Uuid) -> Vec<u8> {
    format!("op/v1/file|{account}|{file}").into_bytes()
}

/// Pads to a multiple of 4 KiB (length prefix + zeros) so the stored size only
/// roughly reveals the real one.
fn pad(bytes: &[u8]) -> Zeroizing<Vec<u8>> {
    let mut v = Zeroizing::new(Vec::with_capacity(bytes.len() + 4096 + 8));
    v.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
    v.extend_from_slice(bytes);
    let len = v.len().div_ceil(4096) * 4096;
    v.resize(len, 0);
    v
}

fn unpad(v: &[u8]) -> Result<Zeroizing<Vec<u8>>> {
    let n = u64::from_le_bytes(v.get(..8).ok_or(Error::Integrity)?.try_into().map_err(|_| Error::Integrity)?) as usize;
    let body = v.get(8..8 + n).ok_or(Error::Integrity)?;
    Ok(Zeroizing::new(body.to_vec()))
}

/// Keeps a file name displayable and harmless when saved (no paths, no control chars).
pub fn clean_file_name(name: &str) -> String {
    let base = name.rsplit(['/', '\\']).next().unwrap_or(name);
    let cleaned: String = base.chars().filter(|c| !c.is_control() && !matches!(c, '<' | '>' | ':' | '"' | '|' | '?' | '*')).take(200).collect();
    let cleaned = cleaned.trim().trim_matches('.').to_string();
    if cleaned.is_empty() { "archivo".into() } else { cleaned }
}

impl Session {
    /// Encrypts `bytes` and attaches them to the item. Returns the updated item.
    pub fn add_attachment(&mut self, item_id: Uuid, name: &str, mime: Option<String>, bytes: &[u8]) -> Result<Item> {
        if bytes.len() > MAX_ATTACHMENT_BYTES {
            return Err(Error::InvalidParams("file is too large".into()));
        }
        let item = self.get_item(item_id)?;
        if item.data.attachments.len() >= MAX_ATTACHMENTS_PER_ITEM {
            return Err(Error::InvalidParams("too many attachments".into()));
        }
        let mut data = item.data.clone();
        let tx = self.conn().unchecked_transaction()?;
        let att = self.insert_file(name, mime, bytes)?;
        data.attachments.push(att);
        let updated = self.write_item_in_tx(&item, data)?;
        self.update_manifest()?;
        tx.commit()?;
        Ok(updated)
    }

    /// Imports items together with their attached files, in one transaction.
    pub fn create_items_with_files(&mut self, items: Vec<(Uuid, crate::model::ItemData, Vec<crate::import::ImportedFile>)>) -> Result<usize> {
        let n = items.len();
        let tx = self.conn().unchecked_transaction()?;
        for (vault_id, mut data, files) in items {
            data.attachments.clear();
            for f in files.iter().take(MAX_ATTACHMENTS_PER_ITEM) {
                if f.bytes.len() <= MAX_ATTACHMENT_BYTES {
                    data.attachments.push(self.insert_file(&f.name, None, &f.bytes)?);
                }
            }
            self.insert_item(vault_id, data)?;
        }
        self.update_manifest()?;
        tx.commit()?;
        Ok(n)
    }

    /// Adds files and/or a passkey to an existing item (an import matched it as a
    /// duplicate). Files whose name is already attached are skipped. Returns how many
    /// files were added.
    pub fn merge_into_item(&mut self, item_id: Uuid, files: &[crate::import::ImportedFile], passkey: Option<crate::model::Passkey>) -> Result<usize> {
        let item = self.get_item(item_id)?;
        let mut data = item.data.clone();
        let tx = self.conn().unchecked_transaction()?;
        let mut added = 0;
        for f in files {
            let name = clean_file_name(&f.name);
            if data.attachments.len() >= MAX_ATTACHMENTS_PER_ITEM || f.bytes.len() > MAX_ATTACHMENT_BYTES || data.attachments.iter().any(|a| a.name == name) {
                continue;
            }
            data.attachments.push(self.insert_file(&f.name, None, &f.bytes)?);
            added += 1;
        }
        let new_passkey = data.passkey.is_none() && passkey.is_some();
        if new_passkey {
            data.passkey = passkey;
        }
        if added > 0 || new_passkey {
            self.write_item_in_tx(&item, data)?;
            self.update_manifest()?;
            tx.commit()?;
        }
        Ok(added)
    }

    /// Encrypts and stores a file; the caller attaches the returned metadata to an
    /// item and owns the transaction and the manifest.
    pub(crate) fn insert_file(&self, name: &str, mime: Option<String>, bytes: &[u8]) -> Result<Attachment> {
        let id = Uuid::new_v4();
        let key = Key::generate()?;
        let blob = crypto::seal(&key, &aad_file(&self.file.account_id, &id), &pad(bytes))?;
        let now = now_unix();
        let rev = self.next_revision()?;
        let ver = self.next_version()?;
        self.conn().execute(
            "INSERT INTO files(id, data, created_at, updated_at, revision, version) VALUES (?1, ?2, ?3, ?3, ?4, ?5)",
            params![id.to_string(), blob, now, rev, ver],
        )?;
        Ok(Attachment {
            id,
            name: clean_file_name(name),
            size: bytes.len() as u64,
            mime: mime.filter(|m| m.len() < 100),
            created_at: now,
            key: key.as_bytes().to_vec(),
        })
    }

    /// Decrypted contents of an attachment of the item.
    pub fn attachment(&self, item_id: Uuid, file_id: Uuid) -> Result<(Attachment, Zeroizing<Vec<u8>>)> {
        let item = self.get_item(item_id)?;
        let att = item.data.attachments.iter().find(|a| a.id == file_id).ok_or_else(|| Error::NotFound(format!("file {file_id}")))?.clone();
        let blob: Vec<u8> = self
            .conn()
            .query_row("SELECT data FROM files WHERE id = ?1 AND deleted = 0", [file_id.to_string()], |r| r.get(0))
            .optional()?
            .ok_or_else(|| Error::NotFound(format!("file {file_id} (not synced yet)")))?;
        let key = Key::from_slice(&att.key)?;
        let padded = crypto::open(&key, &aad_file(&self.file.account_id, &file_id), &blob)?;
        let bytes = unpad(&padded)?;
        if bytes.len() as u64 != att.size {
            return Err(Error::Integrity);
        }
        Ok((att, bytes))
    }

    /// Removes an attachment (its file row becomes a tombstone, synced as a deletion).
    pub fn remove_attachment(&mut self, item_id: Uuid, file_id: Uuid) -> Result<Item> {
        let item = self.get_item(item_id)?;
        let mut data = item.data.clone();
        let before = data.attachments.len();
        data.attachments.retain(|a| a.id != file_id);
        if data.attachments.len() == before {
            return Err(Error::NotFound(format!("file {file_id}")));
        }
        let tx = self.conn().unchecked_transaction()?;
        self.tombstone_files(&[file_id])?;
        let updated = self.write_item_in_tx(&item, data)?;
        self.update_manifest()?;
        tx.commit()?;
        Ok(updated)
    }

    /// Marks file rows as deleted and drops their ciphertext.
    pub(crate) fn tombstone_files(&self, ids: &[Uuid]) -> Result<()> {
        for id in ids {
            let rev = self.next_revision()?;
            let ver = self.next_version()?;
            self.conn().execute(
                "UPDATE files SET data = x'', deleted = 1, updated_at = ?2, revision = ?3, version = ?4 WHERE id = ?1 AND deleted = 0",
                params![id.to_string(), now_unix(), rev, ver],
            )?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn padding_roundtrip_and_names() {
        for n in [0, 1, 4087, 4088, 10_000] {
            let data = vec![7u8; n];
            let p = pad(&data);
            assert_eq!(p.len() % 4096, 0);
            assert_eq!(&*unpad(&p).unwrap(), &data);
        }
        assert_eq!(clean_file_name("..\\..\\Windows\\evil.exe"), "evil.exe");
        assert_eq!(clean_file_name("a/b/c:d?.pdf"), "cd.pdf");
        assert_eq!(clean_file_name("..."), "archivo");
    }
}
