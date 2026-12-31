//! Travel Mode: hidden vaults leave the device (and its file), sync does not bring
//! them back, and they return with the capsule + code or from another device.

use op_core::model::{Category, ItemData, VaultData};
use op_core::sync;
use op_core::{Error, Session, VaultFile, crypto::KdfParams};
use tempfile::TempDir;

const PW: &str = "correct horse battery staple";

fn login(title: &str, password: &str) -> ItemData {
    let mut d = ItemData::default();
    d.title = title.into();
    d.category = Category::Login;
    d.password = Some(password.into());
    d
}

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

fn file_contains(path: &std::path::Path, needle: &[u8]) -> bool {
    let mut all = std::fs::read(path).unwrap();
    if let Ok(wal) = std::fs::read(path.with_extension("opvault-wal")) {
        all.extend(wal);
    }
    all.windows(needle.len()).any(|w| w == needle)
}

#[test]
fn travel_mode_removes_restores_and_survives_sync() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("a.opvault");
    let (mut a, sk) = VaultFile::create(&path, PW, KdfParams::MINIMUM).unwrap();
    let personal = a.list_vaults().unwrap()[0].id;
    a.create_item(personal, login("Amazon", "pw-a")).unwrap();
    let work = a.create_vault(VaultData { name: "Work".into(), icon: None, safe_for_travel: false, group: None }).unwrap().id;
    let gh = a.create_item(work, login("GitHub", "pw-g")).unwrap().id;
    let work_id = work.to_string();

    // Device B (stays at home) has everything.
    let header = a.account_header().unwrap();
    let mut b = VaultFile::create_replica(dir.path().join("b.opvault"), &header).unwrap().unlock(PW, &sk).unwrap();
    exchange(&mut a, &mut b);

    let t = a.travel_enable(&[]).unwrap();
    assert_eq!((t.hidden_vaults, t.hidden_items), (1, 1));
    assert!(a.travel_active());
    assert_eq!(titles(&a), ["Amazon"]);
    assert_eq!(a.list_vaults().unwrap().len(), 1);
    assert!(a.get_item(gh).is_err());
    assert!(!a.integrity_warning());
    // Not even the ids of the hidden rows remain in the file.
    assert!(!file_contains(&path, work_id.as_bytes()));
    assert!(!file_contains(&path, gh.to_string().as_bytes()));

    // Unlocking again with the master password still shows nothing hidden.
    drop(a.lock());
    let mut a = VaultFile::open(&path).unwrap().unlock(PW, &sk).unwrap();
    assert!(a.travel_active());
    assert!(!a.integrity_warning());

    // Sync with the home device: B keeps its copy and A does not take it back.
    b.create_item(work, login("Jira", "pw-j")).unwrap();
    b.create_item(personal, login("Netflix", "pw-n")).unwrap();
    exchange(&mut a, &mut b);
    assert_eq!(titles(&a), ["Amazon", "Netflix"]);
    assert_eq!(titles(&b), ["Amazon", "GitHub", "Jira", "Netflix"]);

    // Key rotation is refused while travelling.
    assert!(matches!(a.rotate_keys(PW, &sk, None), Err(Error::InvalidParams(_))));

    // Wrong code: nothing changes.
    let wrong = "OPT-AAAA-AAAA-AAAA-AAAA-AAAA-AAAA-AAAA-AAAA";
    assert!(matches!(a.travel_restore(&t.capsule, wrong), Err(Error::InvalidCredentials)));
    assert!(a.travel_active());

    // Right code: the vault is back (Jira arrives with the next sync).
    a.travel_restore(&t.capsule, &t.code.display()).unwrap();
    assert!(!a.travel_active());
    assert_eq!(titles(&a), ["Amazon", "GitHub", "Netflix"]);
    exchange(&mut a, &mut b);
    assert_eq!(titles(&a), ["Amazon", "GitHub", "Jira", "Netflix"]);
    assert!(!a.integrity_warning());
}

#[test]
fn travel_mode_can_end_from_another_device() {
    let dir = TempDir::new().unwrap();
    let (mut a, sk) = VaultFile::create(dir.path().join("a.opvault"), PW, KdfParams::MINIMUM).unwrap();
    let work = a.create_vault(VaultData { name: "Work".into(), icon: None, safe_for_travel: false, group: None }).unwrap().id;
    a.create_item(work, login("GitHub", "pw-g")).unwrap();
    let header = a.account_header().unwrap();
    sync::verify_header(&header, PW, &sk).unwrap();
    let mut b = VaultFile::create_replica(dir.path().join("b.opvault"), &header).unwrap().unlock(PW, &sk).unwrap();
    exchange(&mut a, &mut b);

    a.travel_enable(&[]).unwrap();
    assert!(titles(&a).is_empty());
    a.travel_end_from_devices().unwrap();
    exchange(&mut a, &mut b);
    assert_eq!(titles(&a), ["GitHub"]);
}

#[test]
fn travel_mode_needs_a_vault_to_hide_and_one_to_keep() {
    let dir = TempDir::new().unwrap();
    let (mut a, _) = VaultFile::create(dir.path().join("a.opvault"), PW, KdfParams::MINIMUM).unwrap();
    assert!(a.travel_enable(&[]).is_err(), "nothing to hide");
    let personal = a.list_vaults().unwrap().remove(0);
    a.update_vault(personal.id, VaultData { safe_for_travel: false, ..personal.data.clone() }).unwrap();
    assert!(a.travel_enable(&[]).is_err(), "would hide every vault");
}
