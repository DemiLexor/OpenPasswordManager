use op_core::crypto::KdfParams;
use op_core::model::{Category, ItemData, VaultData};
use op_core::{Error, SecretKey, VaultFile};

const KDF: KdfParams = KdfParams::MINIMUM;
const PW: &str = "correct horse battery staple";

fn login(title: &str, password: &str) -> ItemData {
    let mut d = ItemData::default();
    d.title = title.into();
    d.category = Category::Login;
    d.username = Some("demo@example.com".into());
    d.password = Some(password.into());
    d.urls = vec!["https://example.com".into()];
    d.otp = Some("JBSWY3DPEHPK3PXP".into());
    d.notes = Some("nota privada".into());
    d.tags = vec!["trabajo".into()];
    d
}

#[test]
fn create_lock_unlock_roundtrip() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.opvault");

    let (mut s, sk) = VaultFile::create(&path, PW, KDF).unwrap();
    let vault = s.list_vaults().unwrap()[0].clone();
    assert_eq!(vault.data.name, "Personal");
    let item = s.create_item(vault.id, login("GitHub", "s3cr3t-P@ss")).unwrap();
    let sk_text = sk.display();
    drop(s.lock());

    let s = VaultFile::open(&path).unwrap().unlock(PW, &SecretKey::parse(&sk_text).unwrap()).unwrap();
    let got = s.get_item(item.id).unwrap();
    assert_eq!(got.data.title, "GitHub");
    assert_eq!(got.data.password.as_deref(), Some("s3cr3t-P@ss"));
    assert_eq!(s.list_items(None).unwrap().len(), 1);
}

#[test]
fn wrong_password_or_secret_key_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.opvault");
    let (s, sk) = VaultFile::create(&path, PW, KDF).unwrap();
    drop(s);

    let r = VaultFile::open(&path).unwrap().unlock("wrong password!", &sk);
    assert!(matches!(r, Err(Error::InvalidCredentials)));
    let other = SecretKey::generate().unwrap();
    let r = VaultFile::open(&path).unwrap().unlock(PW, &other);
    assert!(matches!(r, Err(Error::InvalidCredentials)));
}

/// The raw database file must not contain any plaintext secret.
#[test]
fn no_plaintext_on_disk() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.opvault");
    let (mut s, _sk) = VaultFile::create(&path, PW, KDF).unwrap();
    let v = s.list_vaults().unwrap()[0].id;
    s.create_item(v, login("UniqueTitleMarker", "UniquePasswordMarker")).unwrap();
    drop(s);

    let mut bytes = std::fs::read(&path).unwrap();
    if let Ok(wal) = std::fs::read(path.with_extension("opvault-wal")) {
        bytes.extend(wal);
    }
    let hay = String::from_utf8_lossy(&bytes);
    for needle in ["UniqueTitleMarker", "UniquePasswordMarker", "demo@example.com", "JBSWY3DPEHPK3PXP", "nota privada", "trabajo", "Personal", "example.com"] {
        assert!(!hay.contains(needle), "plaintext '{needle}' leaked to disk");
    }
}

/// Copying an encrypted blob from one row to another must be detected (AAD binding).
#[test]
fn swapped_ciphertext_detected() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.opvault");
    let (mut s, sk) = VaultFile::create(&path, PW, KDF).unwrap();
    let v = s.list_vaults().unwrap()[0].id;
    let a = s.create_item(v, login("A", "aaaaaaaa")).unwrap();
    let b = s.create_item(v, login("B", "bbbbbbbb")).unwrap();
    drop(s);

    let conn = rusqlite::Connection::open(&path).unwrap();
    conn.execute(
        "UPDATE items SET data = (SELECT data FROM items WHERE id = ?1) WHERE id = ?2",
        [a.id.to_string(), b.id.to_string()],
    )
    .unwrap();
    drop(conn);

    let s = VaultFile::open(&path).unwrap().unlock(PW, &sk).unwrap();
    assert!(s.get_item(a.id).is_ok());
    assert!(matches!(s.get_item(b.id), Err(Error::Integrity)));
}

#[test]
fn downgraded_kdf_header_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.opvault");
    drop(VaultFile::create(&path, PW, KDF).unwrap());
    let conn = rusqlite::Connection::open(&path).unwrap();
    conn.execute("UPDATE meta SET value = ?1 WHERE key = 'kdf'", [br#"{"m_cost":8,"t_cost":1,"p_cost":1}"#.to_vec()])
        .unwrap();
    drop(conn);
    assert!(matches!(VaultFile::open(&path), Err(Error::InvalidParams(_))));
}

#[test]
fn update_history_move_delete() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.opvault");
    let (mut s, _sk) = VaultFile::create(&path, PW, KDF).unwrap();
    let personal = s.list_vaults().unwrap()[0].id;
    let work = s.create_vault(VaultData { name: "Trabajo".into(), ..Default::default() }).unwrap().id;

    let item = s.create_item(personal, login("Mail", "first-pass")).unwrap();
    let updated = s.update_item(item.id, login("Mail", "second-pass")).unwrap();
    assert_eq!(updated.data.password_history.len(), 1);
    assert_eq!(updated.data.password_history[0].password, "first-pass");

    let moved = s.move_item(item.id, work).unwrap();
    assert_eq!(moved.vault_id, work);
    assert_eq!(s.list_items(Some(work)).unwrap().len(), 1);
    assert_eq!(s.list_items(Some(personal)).unwrap().len(), 0);

    s.delete_item(item.id).unwrap();
    assert!(matches!(s.get_item(item.id), Err(Error::NotFound(_))));

    s.create_item(work, login("X", "y")).unwrap();
    s.delete_vault(work).unwrap();
    assert_eq!(s.list_vaults().unwrap().len(), 1);
    assert!(s.list_items(None).unwrap().is_empty());
}

#[test]
fn change_master_password() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.opvault");
    let (mut s, sk) = VaultFile::create(&path, PW, KDF).unwrap();
    assert!(matches!(s.change_master_password("bad-current", "new password 123", &sk), Err(Error::InvalidCredentials)));
    s.change_master_password(PW, "new password 123", &sk).unwrap();
    drop(s);
    assert!(VaultFile::open(&path).unwrap().unlock(PW, &sk).is_err());
    assert!(VaultFile::open(&path).unwrap().unlock("new password 123", &sk).is_ok());
}

#[test]
fn backup_opens_with_same_credentials() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.opvault");
    let backup = dir.path().join("backup.opvault");
    let (mut s, sk) = VaultFile::create(&path, PW, KDF).unwrap();
    let v = s.list_vaults().unwrap()[0].id;
    let item = s.create_item(v, login("Backed up", "pw-123456")).unwrap();
    s.backup_to(&backup).unwrap();
    assert!(matches!(s.backup_to(&backup), Err(Error::AlreadyExists)));
    drop(s);

    let b = VaultFile::open(&backup).unwrap().unlock(PW, &sk).unwrap();
    assert_eq!(b.get_item(item.id).unwrap().data.title, "Backed up");
}

fn raw(path: &std::path::Path) -> rusqlite::Connection {
    rusqlite::Connection::open(path).unwrap()
}

#[test]
fn untouched_vault_has_no_integrity_warning() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.opvault");
    let (mut s, sk) = VaultFile::create(&path, PW, KDF).unwrap();
    let v = s.list_vaults().unwrap()[0].id;
    let it = s.create_item(v, login("A", "aaaaaaaa")).unwrap();
    s.update_item(it.id, login("A", "bbbbbbbb")).unwrap();
    drop(s);
    let s = VaultFile::open(&path).unwrap().unlock(PW, &sk).unwrap();
    assert!(!s.integrity_warning());
}

/// Attacker deletes a row directly in the database file.
#[test]
fn deleted_row_detected() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.opvault");
    let (mut s, sk) = VaultFile::create(&path, PW, KDF).unwrap();
    let v = s.list_vaults().unwrap()[0].id;
    let it = s.create_item(v, login("A", "aaaaaaaa")).unwrap();
    s.create_item(v, login("B", "bbbbbbbb")).unwrap();
    drop(s);
    raw(&path).execute("DELETE FROM items WHERE id = ?1", [it.id.to_string()]).unwrap();
    let mut s = VaultFile::open(&path).unwrap().unlock(PW, &sk).unwrap();
    assert!(s.integrity_warning());
    s.acknowledge_integrity().unwrap();
    drop(s);
    assert!(!VaultFile::open(&path).unwrap().unlock(PW, &sk).unwrap().integrity_warning());
}

/// Attacker restores an old (validly encrypted) version of a row, e.g. an old password.
#[test]
fn rolled_back_row_detected() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.opvault");
    let (mut s, sk) = VaultFile::create(&path, PW, KDF).unwrap();
    let v = s.list_vaults().unwrap()[0].id;
    let it = s.create_item(v, login("A", "old-password")).unwrap();
    let old: (Vec<u8>, i64) = raw(&path)
        .query_row("SELECT data, revision FROM items WHERE id = ?1", [it.id.to_string()], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap();
    s.update_item(it.id, login("A", "new-password")).unwrap();
    let cur_rev = s.get_item(it.id).unwrap().revision;
    drop(s);
    // Restore old ciphertext and even forge the current revision number.
    raw(&path)
        .execute("UPDATE items SET data = ?1, revision = ?2 WHERE id = ?3", rusqlite::params![old.0, cur_rev, it.id.to_string()])
        .unwrap();
    let _ = old.1;
    let s = VaultFile::open(&path).unwrap().unlock(PW, &sk).unwrap();
    assert!(s.integrity_warning());
}

/// A crafted vault file (e.g. a malicious "backup") with extra SQL objects is refused.
#[test]
fn malicious_schema_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.opvault");
    drop(VaultFile::create(&path, PW, KDF).unwrap());
    raw(&path)
        .execute_batch("CREATE TRIGGER evil AFTER INSERT ON items BEGIN DELETE FROM items; END;")
        .unwrap();
    assert!(matches!(VaultFile::open(&path), Err(Error::InvalidParams(_))));
}

#[test]
fn settings_blob_is_encrypted_and_bound() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.opvault");
    let (s, sk) = VaultFile::create(&path, PW, KDF).unwrap();
    assert!(s.settings_blob().unwrap().is_none());
    s.set_settings_blob(br#"{"autoLockMinutes":1}"#).unwrap();
    drop(s);
    let bytes = std::fs::read(&path).unwrap();
    assert!(!String::from_utf8_lossy(&bytes).contains("autoLockMinutes"));
    let s = VaultFile::open(&path).unwrap().unlock(PW, &sk).unwrap();
    assert_eq!(&s.settings_blob().unwrap().unwrap()[..], br#"{"autoLockMinutes":1}"#);
}

#[test]
fn short_master_password_rejected() {
    let dir = tempfile::tempdir().unwrap();
    assert!(VaultFile::create(dir.path().join("x.opvault"), "short1234", KDF).is_err());
}
