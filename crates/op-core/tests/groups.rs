//! Groups shared between different accounts through a common folder.

use op_core::groups::{ROLE_MEMBER, ROLE_VIEWER};
use op_core::model::{Category, ItemData};
use op_core::{Session, VaultFile, crypto::KdfParams};
use tempfile::TempDir;

const PW: &str = "correct horse battery staple";

fn account(dir: &TempDir, name: &str) -> (Session, op_core::SecretKey) {
    VaultFile::create(dir.path().join(format!("{name}.opvault")), PW, KdfParams::MINIMUM).unwrap()
}

fn login(title: &str, pw: &str) -> ItemData {
    let mut d = ItemData::default();
    d.title = title.into();
    d.category = Category::Login;
    d.password = Some(pw.into());
    d
}

fn titles(s: &Session, vault: uuid::Uuid) -> Vec<String> {
    let mut t: Vec<String> = s.list_items(Some(vault)).unwrap().into_iter().map(|i| i.data.title.clone()).collect();
    t.sort();
    t
}

fn all_files(dir: &std::path::Path) -> Vec<u8> {
    let mut out = Vec::new();
    for e in walk(dir) {
        out.extend(std::fs::read(e).unwrap());
    }
    out
}
fn walk(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut v = Vec::new();
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        if e.path().is_dir() { v.extend(walk(&e.path())) } else { v.push(e.path()) }
    }
    v
}

#[test]
fn family_group_end_to_end() {
    let dir = TempDir::new().unwrap();
    let shared = dir.path().join("OneDrive-shared");
    std::fs::create_dir_all(&shared).unwrap();
    let (mut ana, ana_sk) = account(&dir, "ana");
    let (mut ben, _) = account(&dir, "ben");
    let (mut cid, _) = account(&dir, "cid");

    let g = ana.group_create("Familia", "family", &shared, "Ana").unwrap();
    let info = ana.group_info(g.id).unwrap();
    assert!(info.folder_ok && info.members.len() == 1 && info.role == "owner");
    let folder = std::path::PathBuf::from(&info.folder);

    // Ben is not invited yet: the preview says so and joining fails.
    let p = ben.group_inspect(&folder).unwrap();
    assert!(!p.invited && p.name.is_empty());
    let owner_ed = info.owner.ed25519;
    assert!(ben.group_join(&folder, &owner_ed).is_err());

    // Ana adds Ben (member) and Cid (viewer) from their contact cards.
    let ben_card = op_core::sharing::Contact::parse_card(&ben.identity().unwrap().public("Ben").card()).unwrap();
    let cid_card = cid.identity().unwrap().public("Cid");
    ana.group_set_member(g.id, ben_card.clone(), ROLE_MEMBER).unwrap();
    ana.group_set_member(g.id, cid_card, ROLE_VIEWER).unwrap();
    ana.create_item(g.id, login("Netflix", "pw-netflix")).unwrap();
    ana.group_sync(g.id).unwrap();

    let p = ben.group_inspect(&folder).unwrap();
    assert!(p.invited && p.name == "Familia" && p.members.len() == 3);
    // A wrong owner key (swapped folder) is refused.
    assert!(ben.group_join(&folder, &[7u8; 32]).is_err());
    let bg = ben.group_join(&folder, &p.owner.ed25519).unwrap();
    assert_eq!(bg.id, g.id);
    assert_eq!(titles(&ben, g.id), ["Netflix"]);
    cid.group_join(&folder, &p.owner.ed25519).unwrap();

    // Ben edits and adds; Ana receives. Cid (viewer) writes nothing that counts.
    let nf = ben.list_items(Some(g.id)).unwrap()[0].clone();
    let mut d = nf.data.clone();
    d.password = Some("pw-netflix-2".into());
    ben.update_item(nf.id, d).unwrap();
    ben.create_item(g.id, login("Wifi casa", "pw-wifi")).unwrap();
    ben.group_sync(g.id).unwrap();
    cid.create_item(g.id, login("Cid spam", "x")).unwrap();
    cid.group_sync(g.id).unwrap();
    ana.group_sync(g.id).unwrap();
    assert_eq!(titles(&ana, g.id), ["Netflix", "Wifi casa"]);
    let nf_ana = ana.get_item(nf.id).unwrap();
    assert_eq!(nf_ana.data.password.as_deref(), Some("pw-netflix-2"));

    // Deletions travel.
    ana.delete_item(nf.id).unwrap();
    ana.group_sync(g.id).unwrap();
    ben.group_sync(g.id).unwrap();
    assert_eq!(titles(&ben, g.id), ["Wifi casa"]);

    // The folder holds no plaintext.
    let bytes = all_files(&folder);
    for secret in [&b"pw-wifi"[..], b"Wifi casa", b"Familia", b"Netflix"] {
        assert!(!bytes.windows(secret.len()).any(|w| w == secret), "{:?} leaked", String::from_utf8_lossy(secret));
    }

    // Ana's key rotation (lost device) keeps the group working.
    ana.rotate_keys(PW, &ana_sk, None).unwrap();
    ana.create_item(g.id, login("Disney+", "pw-d")).unwrap();
    ana.group_sync(g.id).unwrap();
    ben.group_sync(g.id).unwrap();
    assert_eq!(titles(&ben, g.id), ["Disney+", "Wifi casa"]);

    // Removing Ben rotates the group key: he loses access to new data.
    ana.group_remove_member(g.id, &ben_card.fingerprint()).unwrap();
    ana.create_item(g.id, login("Secreto nuevo", "pw-new")).unwrap();
    ana.group_sync(g.id).unwrap();
    let st = ben.group_sync(g.id).unwrap();
    assert!(st.removed);
    assert!(ben.list_vaults().unwrap().iter().all(|v| v.id != g.id));
    // Cid (still a viewer) follows the new key; his own local item was never shared.
    cid.group_sync(g.id).unwrap();
    assert_eq!(titles(&cid, g.id), ["Cid spam", "Disney+", "Secreto nuevo", "Wifi casa"]);
    assert!(!titles(&ana, g.id).contains(&"Cid spam".to_string()));
    assert!(!ana.integrity_warning() && !cid.integrity_warning());
}

#[test]
fn only_the_owner_manages_members() {
    let dir = TempDir::new().unwrap();
    let (mut ana, _) = account(&dir, "ana");
    let (mut ben, _) = account(&dir, "ben");
    let g = ana.group_create("Trabajo", "work", dir.path(), "Ana").unwrap();
    let folder = std::path::PathBuf::from(ana.group_info(g.id).unwrap().folder);
    ana.group_set_member(g.id, ben.identity().unwrap().public("Ben"), ROLE_MEMBER).unwrap();
    let p = ben.group_inspect(&folder).unwrap();
    ben.group_join(&folder, &p.owner.ed25519).unwrap();
    let eve = ana.identity().unwrap().public("x");
    assert!(ben.group_set_member(g.id, eve, ROLE_MEMBER).is_err());
    assert!(ben.group_remove_member(g.id, "whatever").is_err());
    assert!(ana.group_create("X", "nope", dir.path(), "Ana").is_err());
}
