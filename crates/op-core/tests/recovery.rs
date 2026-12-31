//! Recovery code: lost master password / Secret Key, sync to other devices, rotation.

use op_core::crypto::KdfParams;
use op_core::model::ItemData;
use op_core::recovery::RecoveryStatus;
use op_core::{Error, Session, VaultFile};
use tempfile::TempDir;

const PW: &str = "correct horse battery staple";
const NEW_PW: &str = "a brand new master password";

fn exchange(x: &mut Session, y: &mut Session) {
    let to_y = x.sync_changes_for(&y.sync_digest().unwrap()).unwrap();
    let to_x = y.sync_changes_for(&x.sync_digest().unwrap()).unwrap();
    y.sync_apply(to_y).unwrap();
    x.sync_apply(to_x).unwrap();
}

#[test]
fn recovers_a_forgotten_password_and_secret_key() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("a.opvault");
    let (mut s, sk) = VaultFile::create(&path, PW, KdfParams::MINIMUM).unwrap();
    let vault = s.list_vaults().unwrap()[0].id;
    let mut d = ItemData::default();
    d.title = "Bank".into();
    let id = s.create_item(vault, d).unwrap().id;
    assert_eq!(s.recovery_status().unwrap(), RecoveryStatus::None);
    assert!(matches!(s.create_recovery_code("wrong password!", &sk), Err(Error::InvalidCredentials)));
    let code = s.create_recovery_code(PW, &sk).unwrap();
    assert_eq!(s.recovery_status().unwrap(), RecoveryStatus::Active);
    drop(s.lock());

    // Wrong code, short password: rejected, nothing changes.
    let f = VaultFile::open(&path).unwrap();
    assert!(f.has_recovery_code());
    assert!(matches!(f.recover("OPR-AAAA-AAAA-AAAA-AAAA-AAAA-AAAA-AAAA-AAAA", NEW_PW), Err(Error::InvalidCredentials)));
    assert!(VaultFile::open(&path).unwrap().recover(&code.display(), "short").is_err());

    let r = VaultFile::open(&path).unwrap().recover(&code.display(), NEW_PW).unwrap();
    assert_eq!(r.session.get_item(id).unwrap().data.title, "Bank");
    assert!(!r.session.integrity_warning());
    let (new_sk, new_code) = (r.secret_key.clone(), r.recovery_code.clone());
    drop(r.session.lock());

    // Old credentials and the used code no longer work; the new ones do.
    assert!(VaultFile::open(&path).unwrap().unlock(PW, &sk).is_err());
    assert!(VaultFile::open(&path).unwrap().recover(&code.display(), NEW_PW).is_err());
    let s = VaultFile::open(&path).unwrap().unlock(NEW_PW, &new_sk).unwrap();
    assert_eq!(s.recovery_status().unwrap(), RecoveryStatus::Active);
    drop(s.lock());
    assert!(VaultFile::open(&path).unwrap().recover(&new_code.display(), PW).is_ok());
}

#[test]
fn code_syncs_and_recovery_propagates() {
    let dir = TempDir::new().unwrap();
    let (mut a, sk) = VaultFile::create(dir.path().join("a.opvault"), PW, KdfParams::MINIMUM).unwrap();
    let mut b = VaultFile::create_replica(dir.path().join("b.opvault"), &a.account_header().unwrap()).unwrap().unlock(PW, &sk).unwrap();
    let code = a.create_recovery_code(PW, &sk).unwrap();
    exchange(&mut a, &mut b);
    assert_eq!(b.recovery_status().unwrap(), RecoveryStatus::Active);

    // Recover on B (e.g. A was lost); A learns the new credentials by sync.
    drop(b.lock());
    let mut r = VaultFile::open(dir.path().join("b.opvault")).unwrap().recover(&code.display(), NEW_PW).unwrap();
    exchange(&mut r.session, &mut a);
    drop(a.lock());
    assert!(VaultFile::open(dir.path().join("a.opvault")).unwrap().unlock(NEW_PW, &r.secret_key).is_ok());
}

#[test]
fn removal_rotation_and_tampering() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("a.opvault");
    let (mut s, sk) = VaultFile::create(&path, PW, KdfParams::MINIMUM).unwrap();
    s.create_recovery_code(PW, &sk).unwrap();
    s.remove_recovery_code(PW, &sk).unwrap();
    assert_eq!(s.recovery_status().unwrap(), RecoveryStatus::None);

    // Rotation drops the code (it wrapped the old Account Key).
    let code = s.create_recovery_code(PW, &sk).unwrap();
    let new_sk = s.rotate_keys(PW, &sk, None).unwrap();
    assert_eq!(s.recovery_status().unwrap(), RecoveryStatus::None);
    drop(s.lock());
    assert!(VaultFile::open(&path).unwrap().recover(&code.display(), NEW_PW).is_err());

    // A wrap from another account planted in the file is reported as damaged.
    let (mut other, osk) = VaultFile::create(dir.path().join("o.opvault"), PW, KdfParams::MINIMUM).unwrap();
    let ocode = other.create_recovery_code(PW, &osk).unwrap();
    drop(other.lock());
    let foreign: Vec<u8> = rusqlite::Connection::open(dir.path().join("o.opvault")).unwrap()
        .query_row("SELECT value FROM meta WHERE key = 'recovery'", [], |r| r.get(0)).unwrap();
    rusqlite::Connection::open(&path).unwrap()
        .execute("INSERT OR REPLACE INTO meta(key, value) VALUES ('recovery', ?1)", [foreign]).unwrap();
    let s = VaultFile::open(&path).unwrap().unlock(PW, &new_sk).unwrap();
    assert_eq!(s.recovery_status().unwrap(), RecoveryStatus::Damaged);
    drop(s.lock());
    assert!(VaultFile::open(&path).unwrap().recover(&ocode.display(), NEW_PW).is_err());
}
