//! Two (and three) devices of one account syncing through `op_core::sync`.

use op_core::model::{Category, ItemData, VaultData};
use op_core::sync::{self, RecordKind};
use op_core::{Error, SecretKey, Session, VaultFile, crypto::KdfParams};
use tempfile::TempDir;

const PW: &str = "correct horse battery staple";

fn kdf() -> KdfParams {
    KdfParams::MINIMUM
}

fn login(title: &str, password: &str) -> ItemData {
    let mut d = ItemData::default();
    d.title = title.into();
    d.category = Category::Login;
    d.password = Some(password.into());
    d
}

/// Device A creates the account; device B joins with the header + password + Secret Key.
fn two_devices(dir: &TempDir) -> (Session, Session, SecretKey) {
    let (a, sk) = VaultFile::create(dir.path().join("a.opvault"), PW, kdf()).unwrap();
    let header = a.account_header().unwrap();
    sync::verify_header(&header, PW, &sk).unwrap();
    assert!(matches!(sync::verify_header(&header, "wrong password!!", &sk), Err(Error::InvalidCredentials)));
    let b = VaultFile::create_replica(dir.path().join("b.opvault"), &header).unwrap().unlock(PW, &sk).unwrap();
    (a, b, sk)
}

/// One full exchange in both directions, as the LAN transport does it.
fn exchange(x: &mut Session, y: &mut Session) {
    let dx = x.sync_digest().unwrap();
    let dy = y.sync_digest().unwrap();
    let to_y = x.sync_changes_for(&dy).unwrap();
    let to_x = y.sync_changes_for(&dx).unwrap();
    y.sync_apply(to_y).unwrap();
    x.sync_apply(to_x).unwrap();
}

fn titles(s: &Session) -> Vec<String> {
    let mut t: Vec<String> = s.list_items(None).unwrap().into_iter().map(|i| i.data.title.clone()).collect();
    t.sort();
    t
}

#[test]
fn new_device_receives_everything_and_edits_flow_both_ways() {
    let dir = TempDir::new().unwrap();
    let (mut a, mut b, _) = two_devices(&dir);
    let personal = a.list_vaults().unwrap()[0].id;
    a.create_item(personal, login("Amazon", "pw-a")).unwrap();
    let work = a.create_vault(VaultData { name: "Work".into(), icon: None, safe_for_travel: false, group: None }).unwrap().id;
    let gh = a.create_item(work, login("GitHub", "pw-g")).unwrap().id;

    exchange(&mut a, &mut b);
    assert_eq!(titles(&b), ["Amazon", "GitHub"]);
    assert_eq!(b.list_vaults().unwrap().len(), 2);
    assert!(!b.integrity_warning());

    // Edit on B, delete on A, then sync again.
    let mut d = b.get_item(gh).unwrap().data.clone();
    d.password = Some("pw-g2".into());
    b.update_item(gh, d).unwrap();
    let amazon = a.list_items(None).unwrap().into_iter().find(|i| i.data.title == "Amazon").unwrap().id;
    a.delete_item(amazon).unwrap();
    exchange(&mut a, &mut b);

    for s in [&a, &b] {
        assert_eq!(titles(s), ["GitHub"]);
        let g = s.get_item(gh).unwrap();
        assert_eq!(g.data.password.as_deref(), Some("pw-g2"));
        assert_eq!(g.data.password_history[0].password, "pw-g");
    }
    // Nothing left to send once both sides agree.
    assert!(a.sync_changes_for(&b.sync_digest().unwrap()).unwrap().is_empty());
    assert!(b.sync_changes_for(&a.sync_digest().unwrap()).unwrap().is_empty());
}

#[test]
fn last_writer_wins_and_converges_across_three_devices() {
    let dir = TempDir::new().unwrap();
    let (mut a, mut b, sk) = two_devices(&dir);
    let mut c = VaultFile::create_replica(dir.path().join("c.opvault"), &a.account_header().unwrap()).unwrap().unlock(PW, &sk).unwrap();
    let v = a.list_vaults().unwrap()[0].id;
    let id = a.create_item(v, login("Bank", "one")).unwrap().id;
    exchange(&mut a, &mut b);
    exchange(&mut a, &mut c);

    // Concurrent edits while offline: the later write wins everywhere.
    let mut d = b.get_item(id).unwrap().data.clone();
    d.title = "Bank (B)".into();
    b.update_item(id, d).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(5));
    let mut d = c.get_item(id).unwrap().data.clone();
    d.title = "Bank (C)".into();
    c.update_item(id, d).unwrap();

    exchange(&mut b, &mut a);
    exchange(&mut c, &mut a);
    exchange(&mut b, &mut a);
    for s in [&a, &b, &c] {
        assert_eq!(titles(s), ["Bank (C)"]);
    }
}

#[test]
fn deleting_a_vault_propagates() {
    let dir = TempDir::new().unwrap();
    let (mut a, mut b, _) = two_devices(&dir);
    let work = a.create_vault(VaultData { name: "Work".into(), icon: None, safe_for_travel: false, group: None }).unwrap().id;
    a.create_item(work, login("Jira", "x")).unwrap();
    exchange(&mut a, &mut b);
    b.delete_vault(work).unwrap();
    exchange(&mut a, &mut b);
    assert_eq!(a.list_vaults().unwrap().len(), 1);
    assert!(titles(&a).is_empty());
}

#[test]
fn master_password_change_reaches_other_devices() {
    let dir = TempDir::new().unwrap();
    let (mut a, mut b, sk) = two_devices(&dir);
    a.change_master_password(PW, "a brand new master password", &sk).unwrap();
    exchange(&mut a, &mut b);
    drop(b.lock());
    let b = VaultFile::open(dir.path().join("b.opvault")).unwrap();
    assert!(matches!(b.unlock(PW, &sk), Err(Error::InvalidCredentials)));
    let b = VaultFile::open(dir.path().join("b.opvault")).unwrap();
    b.unlock("a brand new master password", &sk).unwrap();
}

#[test]
fn tampered_or_foreign_records_are_rejected() {
    let dir = TempDir::new().unwrap();
    let (mut a, mut b, _) = two_devices(&dir);
    let v = a.list_vaults().unwrap()[0].id;
    a.create_item(v, login("Mail", "secret")).unwrap();
    let mut recs = a.sync_changes_for(&b.sync_digest().unwrap()).unwrap();

    // A forged deletion (or any edited field) fails the record MAC: whole batch refused.
    let i = recs.iter().position(|r| r.kind == RecordKind::Item).unwrap();
    recs[i].deleted = true;
    assert!(matches!(b.sync_apply(recs), Err(Error::Integrity)));
    assert!(titles(&b).is_empty());

    // Records from a different account are refused too.
    let (other, _) = VaultFile::create(dir.path().join("other.opvault"), PW, kdf()).unwrap();
    let foreign = other.sync_changes_for(&[]).unwrap();
    assert!(matches!(b.sync_apply(foreign), Err(Error::Integrity)));
}

#[test]
fn digest_reveals_no_content() {
    let dir = TempDir::new().unwrap();
    let (mut a, _b, _) = two_devices(&dir);
    let v = a.list_vaults().unwrap()[0].id;
    a.create_item(v, login("VerySecretBankName", "hunter2hunter2")).unwrap();
    let json = serde_json::to_string(&a.sync_changes_for(&[]).unwrap()).unwrap()
        + &serde_json::to_string(&a.sync_digest().unwrap()).unwrap();
    assert!(!json.contains("VerySecretBankName") && !json.contains("hunter2") && !json.contains("Personal"));
}
