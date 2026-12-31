//! Attached files and passkeys: encryption, redaction, sync, rotation and export.

use op_core::import::ImportedFile;
use op_core::model::{ItemData, Passkey, VaultData};
use op_core::secure_export::{self, Protection};
use op_core::{Error, Session, VaultFile, crypto::KdfParams};
use tempfile::TempDir;
use zeroize::Zeroizing;

const PW: &str = "correct horse battery staple";

fn login(title: &str) -> ItemData {
    let mut d = ItemData::default();
    d.title = title.into();
    d.password = Some("pw-123456".into());
    d
}

fn passkey() -> Passkey {
    let mut p = Passkey::default();
    p.rp_id = "example.com".into();
    p.credential_id = "Y3JlZA".into();
    p.private_key = "SECRET-KEY-MATERIAL".into();
    p.key_format = "pkcs8".into();
    p
}

fn exchange(x: &mut Session, y: &mut Session) {
    let to_y = x.sync_changes_for(&y.sync_digest().unwrap()).unwrap();
    let to_x = y.sync_changes_for(&x.sync_digest().unwrap()).unwrap();
    y.sync_apply(to_y).unwrap();
    x.sync_apply(to_x).unwrap();
}

fn raw_db_contains(path: &std::path::Path, needle: &[u8]) -> bool {
    let mut all = std::fs::read(path).unwrap();
    if let Ok(b) = std::fs::read(format!("{}-wal", path.display())) {
        all.extend(b);
    }
    all.windows(needle.len()).any(|w| w == needle)
}

#[test]
fn attach_read_redact_and_remove() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("a.opvault");
    let (mut s, sk) = VaultFile::create(&path, PW, KdfParams::MINIMUM).unwrap();
    let vault = s.list_vaults().unwrap()[0].id;
    let id = s.create_item(vault, login("Bank")).unwrap().id;
    let secret = b"PLAINTEXT-ATTACHMENT-CONTENT-0123456789".repeat(100);

    let item = s.add_attachment(id, "..\\statement.pdf", Some("application/pdf".into()), &secret).unwrap();
    let att = item.data.attachments[0].clone();
    assert_eq!(att.name, "statement.pdf");
    assert_eq!(att.size, secret.len() as u64);
    assert_eq!(att.key.len(), 32);
    assert!(!raw_db_contains(&path, b"PLAINTEXT-ATTACHMENT-CONTENT"), "file contents must be encrypted on disk");

    let (_, bytes) = s.attachment(id, att.id).unwrap();
    assert_eq!(&bytes[..], &secret[..]);

    // The UI copy has no keys; saving it back must not lose the attachment.
    let ui = s.get_item(id).unwrap().data.redacted();
    assert!(ui.attachments[0].key.is_empty());
    let mut edited = ui.clone();
    edited.title = "Bank (edited)".into();
    edited.attachments.clear();
    s.update_item(id, edited).unwrap();
    assert_eq!(s.attachment(id, att.id).unwrap().1.len(), secret.len());

    // Moving to another vault keeps the file readable (per-file key).
    let work = s.create_vault(VaultData { name: "Work".into(), ..Default::default() }).unwrap().id;
    s.move_item(id, work).unwrap();
    assert!(s.attachment(id, att.id).is_ok());

    // Survives lock/unlock without integrity warnings.
    drop(s.lock());
    let mut s = VaultFile::open(&path).unwrap().unlock(PW, &sk).unwrap();
    assert!(!s.integrity_warning());
    assert!(s.attachment(id, att.id).is_ok());

    s.remove_attachment(id, att.id).unwrap();
    assert!(matches!(s.attachment(id, att.id), Err(Error::NotFound(_))));
    assert!(s.add_attachment(id, "big.bin", None, &vec![0u8; op_core::attachments::MAX_ATTACHMENT_BYTES + 1]).is_err());
}

#[test]
fn tampering_with_a_file_row_is_detected() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("a.opvault");
    let (mut s, sk) = VaultFile::create(&path, PW, KdfParams::MINIMUM).unwrap();
    let vault = s.list_vaults().unwrap()[0].id;
    let id = s.create_item(vault, login("Bank")).unwrap().id;
    s.add_attachment(id, "a.txt", None, b"hello").unwrap();
    drop(s.lock());
    let raw = rusqlite::Connection::open(&path).unwrap();
    raw.execute("DELETE FROM files", []).unwrap();
    drop(raw);
    let s = VaultFile::open(&path).unwrap().unlock(PW, &sk).unwrap();
    assert!(s.integrity_warning(), "deleting an attachment outside the app must be noticed");
}

#[test]
fn files_sync_and_deletions_propagate() {
    let dir = TempDir::new().unwrap();
    let (mut a, sk) = VaultFile::create(dir.path().join("a.opvault"), PW, KdfParams::MINIMUM).unwrap();
    let mut b = VaultFile::create_replica(dir.path().join("b.opvault"), &a.account_header().unwrap()).unwrap().unlock(PW, &sk).unwrap();
    let vault = a.list_vaults().unwrap()[0].id;
    let id = a.create_item(vault, login("Bank")).unwrap().id;
    let fid = a.add_attachment(id, "scan.png", None, b"PNGDATA").unwrap().data.attachments[0].id;
    exchange(&mut a, &mut b);
    assert_eq!(&b.attachment(id, fid).unwrap().1[..], b"PNGDATA");
    assert!(!b.integrity_warning());

    b.delete_item(id).unwrap();
    exchange(&mut a, &mut b);
    assert!(a.get_item(id).is_err());
    assert!(a.sync_changes_for(&b.sync_digest().unwrap()).unwrap().is_empty());
}

#[test]
fn rotation_keeps_files_and_rejoin_merges_them() {
    let dir = TempDir::new().unwrap();
    let (mut a, sk) = VaultFile::create(dir.path().join("a.opvault"), PW, KdfParams::MINIMUM).unwrap();
    let mut b = VaultFile::create_replica(dir.path().join("b.opvault"), &a.account_header().unwrap()).unwrap().unlock(PW, &sk).unwrap();
    let vault = a.list_vaults().unwrap()[0].id;
    let id = a.create_item(vault, login("Bank")).unwrap().id;
    exchange(&mut a, &mut b);
    // B attaches a file offline; A rotates the keys.
    let fid = b.add_attachment(id, "offline.txt", None, b"made offline").unwrap().data.attachments[0].id;
    let new_sk = a.rotate_keys(PW, &sk, None).unwrap();

    let mut b2 = VaultFile::create_replica(dir.path().join("b2.opvault"), &a.account_header().unwrap()).unwrap().unlock(PW, &new_sk).unwrap();
    exchange(&mut a, &mut b2);
    b2.merge_from(&b).unwrap();
    exchange(&mut a, &mut b2);
    assert_eq!(&a.attachment(id, fid).unwrap().1[..], b"made offline");
    assert!(!a.integrity_warning() && !b2.integrity_warning());
}

#[test]
fn passkeys_are_kept_on_edit_and_redacted() {
    let dir = TempDir::new().unwrap();
    let (mut s, _) = VaultFile::create(dir.path().join("a.opvault"), PW, KdfParams::MINIMUM).unwrap();
    let vault = s.list_vaults().unwrap()[0].id;
    let mut d = login("Site");
    d.passkey = Some(passkey());
    s.create_items_with_files(vec![(vault, d, Vec::new())]).unwrap();
    let id = s.list_items(None).unwrap()[0].id;
    let ui = s.get_item(id).unwrap().data.redacted();
    assert_eq!(ui.passkey.as_ref().unwrap().private_key, "");
    assert_eq!(ui.passkey.as_ref().unwrap().rp_id, "example.com");
    s.update_item(id, ui).unwrap();
    assert_eq!(s.get_item(id).unwrap().data.passkey.as_ref().unwrap().private_key, "SECRET-KEY-MATERIAL");
}

#[test]
fn duplicates_are_completed_with_files_and_passkeys() {
    let dir = TempDir::new().unwrap();
    let (mut s, _) = VaultFile::create(dir.path().join("a.opvault"), PW, KdfParams::MINIMUM).unwrap();
    let vault = s.list_vaults().unwrap()[0].id;
    let id = s.create_item(vault, login("Site")).unwrap().id;
    let files = vec![ImportedFile { name: "recovery.txt".into(), bytes: Zeroizing::new(b"codes".to_vec()) }];
    assert_eq!(s.merge_into_item(id, &files, Some(passkey())).unwrap(), 1);
    assert_eq!(s.merge_into_item(id, &files, Some(passkey())).unwrap(), 0, "same file name is not added twice");
    let it = s.get_item(id).unwrap();
    assert_eq!(it.data.attachments.len(), 1);
    assert!(it.data.passkey.is_some());
}

#[test]
fn encrypted_export_carries_files_and_passkeys() {
    let dir = TempDir::new().unwrap();
    let (mut s, _) = VaultFile::create(dir.path().join("a.opvault"), PW, KdfParams::MINIMUM).unwrap();
    let vault = s.list_vaults().unwrap()[0].id;
    let mut d = login("Site");
    d.passkey = Some(passkey());
    let files = vec![ImportedFile { name: "id.pdf".into(), bytes: Zeroizing::new(b"%PDF-1.7 data".to_vec()) }];
    s.create_items_with_files(vec![(vault, d, files)]).unwrap();
    let it = s.list_items(None).unwrap().remove(0);
    let att = it.data.attachments[0].clone();
    let (_, bytes) = s.attachment(it.id, att.id).unwrap();

    let strong = "Tr0ub4dor&3-horse-Battery!";
    let file = secure_export::seal_export([("Personal", vec![it.data.clone()])], vec![(att.id, bytes)], Protection::Password(strong)).unwrap();
    let report = secure_export::open_export(&file, Protection::Password(strong)).unwrap();
    let imported = &report.items[0];
    assert!(imported.data.attachments.is_empty(), "keys don't travel; contents do");
    assert_eq!(imported.files.len(), 1);
    assert_eq!(&imported.files[0].bytes[..], b"%PDF-1.7 data");
    assert_eq!(imported.data.passkey.as_ref().unwrap().private_key, "SECRET-KEY-MATERIAL");
}

#[test]
fn bitwarden_passkeys_are_imported() {
    let json = r#"{"encrypted":false,"folders":[],"items":[{"type":1,"name":"GitHub","login":{"username":"ana","password":"p4ssw0rd!x",
      "fido2Credentials":[{"credentialId":"abc","keyType":"public-key","keyAlgorithm":"ECDSA","keyCurve":"P-256","keyValue":"MIGHAgEAMBMG",
      "rpId":"github.com","userHandle":"dXNlcg","userName":"ana","counter":"3","creationDate":"2024-05-01T10:00:00.000Z"}]}}]}"#;
    let r = op_core::import::parse(json.as_bytes()).unwrap();
    let pk = r.items[0].data.passkey.as_ref().unwrap();
    assert_eq!((pk.rp_id.as_str(), pk.key_format.as_str(), pk.counter), ("github.com", "pkcs8", Some(3)));
    assert!(pk.created_at.is_some());
    assert!(r.warnings.is_empty());
}
