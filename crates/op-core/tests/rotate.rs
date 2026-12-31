//! Revoking a lost device by rotating the account keys, and trusted devices re-joining.

use op_core::model::{Category, ItemData, VaultData};
use op_core::sync;
use op_core::{Error, SecretKey, Session, VaultFile, crypto::KdfParams};
use tempfile::TempDir;

const PW: &str = "correct horse battery staple";

fn login(title: &str, password: &str) -> ItemData {
    let mut d = ItemData::default();
    d.title = title.into();
    d.category = Category::Login;
    d.password = Some(password.into());
    d
}

fn join(dir: &TempDir, name: &str, from: &Session, pw: &str, sk: &SecretKey) -> Session {
    let header = from.account_header().unwrap();
    VaultFile::create_replica(dir.path().join(name), &header).unwrap().unlock(pw, sk).unwrap()
}

fn exchange(x: &mut Session, y: &mut Session) -> Result<(), Error> {
    let to_y = x.sync_changes_for(&y.sync_digest()?)?;
    let to_x = y.sync_changes_for(&x.sync_digest()?)?;
    y.sync_apply(to_y)?;
    x.sync_apply(to_x)?;
    Ok(())
}

fn find(s: &Session, title: &str) -> Option<ItemData> {
    s.list_items(None).unwrap().into_iter().find(|i| i.data.title == title).map(|i| i.data.clone())
}

#[test]
fn rotation_cuts_off_the_lost_device() {
    let dir = TempDir::new().unwrap();
    let (mut a, sk) = VaultFile::create(dir.path().join("a.opvault"), PW, KdfParams::MINIMUM).unwrap();
    let personal = a.list_vaults().unwrap()[0].id;
    a.create_item(personal, login("Bank", "pw-bank")).unwrap();
    a.set_settings_blob(b"{\"autoLock\":5}").unwrap();
    let mut lost = join(&dir, "lost.opvault", &a, PW, &sk);
    exchange(&mut a, &mut lost).unwrap();
    let old_transport = a.sync_transport_key().unwrap();

    // Wrong credentials: refused, nothing changes.
    assert!(matches!(a.rotate_keys("wrong password!!", &sk, None), Err(Error::InvalidCredentials)));
    assert!(matches!(a.rotate_keys(PW, &sk, Some("short")), Err(Error::InvalidParams(_))));
    exchange(&mut a, &mut lost).unwrap();

    let new_sk = a.rotate_keys(PW, &sk, None).unwrap();
    assert_ne!(new_sk.as_bytes(), sk.as_bytes());
    assert_ne!(a.sync_transport_key().unwrap().as_bytes(), old_transport.as_bytes());

    // The lost device can neither push to nor pull from the rotated device.
    assert!(exchange(&mut a, &mut lost).is_err());
    let from_lost = lost.sync_changes_for(&[]).unwrap();
    assert!(matches!(a.sync_apply(from_lost), Err(Error::Integrity)));
    let from_a = a.sync_changes_for(&[]).unwrap();
    assert!(matches!(lost.sync_apply(from_a), Err(Error::Integrity)));
    // Even with the new header, the old Secret Key no longer opens the account.
    let header = a.account_header().unwrap();
    assert!(matches!(sync::verify_header(&header, PW, &sk), Err(Error::InvalidCredentials)));

    // The rotated file opens only with the new Secret Key and is intact.
    let path = dir.path().join("a.opvault");
    drop(a.lock());
    assert!(matches!(VaultFile::open(&path).unwrap().unlock(PW, &sk), Err(Error::InvalidCredentials)));
    let a = VaultFile::open(&path).unwrap().unlock(PW, &new_sk).unwrap();
    assert!(!a.integrity_warning());
    assert_eq!(find(&a, "Bank").unwrap().password.as_deref(), Some("pw-bank"));
    assert_eq!(a.settings_blob().unwrap().unwrap().as_slice(), b"{\"autoLock\":5}");
}

#[test]
fn rotation_can_also_change_the_master_password() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("a.opvault");
    let (mut a, sk) = VaultFile::create(&path, PW, KdfParams::MINIMUM).unwrap();
    let new_sk = a.rotate_keys(PW, &sk, Some("a brand new master pw")).unwrap();
    drop(a.lock());
    assert!(VaultFile::open(&path).unwrap().unlock(PW, &new_sk).is_err());
    assert!(VaultFile::open(&path).unwrap().unlock("a brand new master pw", &new_sk).is_ok());
}

#[test]
fn trusted_device_rejoins_without_losing_unsynced_edits() {
    let dir = TempDir::new().unwrap();
    let (mut a, sk) = VaultFile::create(dir.path().join("a.opvault"), PW, KdfParams::MINIMUM).unwrap();
    let personal = a.list_vaults().unwrap()[0].id;
    let shared = a.create_item(personal, login("Shared", "v1")).unwrap().id;
    let edited_on_a = a.create_item(personal, login("EditedOnA", "v1")).unwrap().id;
    let mut b = join(&dir, "b.opvault", &a, PW, &sk);
    exchange(&mut a, &mut b).unwrap();

    // B works offline: edits one item, creates another and a new vault.
    let mut d = b.get_item(shared).unwrap().data.clone();
    d.password = Some("v2-from-b".into());
    b.update_item(shared, d).unwrap();
    b.create_item(personal, login("NewOnB", "nb")).unwrap();
    let work = b.create_vault(VaultData { name: "Work".into(), icon: None, safe_for_travel: false, group: None }).unwrap().id;
    b.create_item(work, login("WorkOnB", "wb")).unwrap();

    // Meanwhile A rotates the keys (lost phone) and keeps editing.
    let new_sk = a.rotate_keys(PW, &sk, None).unwrap();
    let mut d = a.get_item(edited_on_a).unwrap().data.clone();
    d.password = Some("v2-from-a".into());
    a.update_item(edited_on_a, d).unwrap();
    assert!(exchange(&mut a, &mut b).is_err(), "B must re-join first");

    // B re-joins with the new Secret Key and merges its old file.
    let mut b2 = join(&dir, "b2.opvault", &a, PW, &new_sk);
    exchange(&mut a, &mut b2).unwrap();
    let merged = b2.merge_from(&b).unwrap();
    assert_eq!(merged, 4, "shared edit, NewOnB, Work vault and WorkOnB");
    exchange(&mut a, &mut b2).unwrap();

    for s in [&a, &b2] {
        assert_eq!(find(s, "Shared").unwrap().password.as_deref(), Some("v2-from-b"));
        assert_eq!(find(s, "EditedOnA").unwrap().password.as_deref(), Some("v2-from-a"));
        assert!(find(s, "NewOnB").is_some());
        assert!(find(s, "WorkOnB").is_some());
        assert_eq!(s.list_vaults().unwrap().len(), 2);
        assert!(!s.integrity_warning());
    }
    assert!(a.sync_changes_for(&b2.sync_digest().unwrap()).unwrap().is_empty());
    assert!(b2.sync_changes_for(&a.sync_digest().unwrap()).unwrap().is_empty());

    // Merging again is a no-op; a different account is refused.
    assert_eq!(b2.merge_from(&b).unwrap(), 0);
    let (other, _) = VaultFile::create(dir.path().join("o.opvault"), PW, KdfParams::MINIMUM).unwrap();
    assert!(matches!(b2.merge_from(&other), Err(Error::InvalidParams(_))));
}
