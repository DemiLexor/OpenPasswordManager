//! Groups (family, work, friends…): vaults shared between several people, synced
//! through a folder they all have (a shared OneDrive / Google Drive / Dropbox folder,
//! a network drive…). There is no server and the folder only ever holds ciphertext.
//!
//! ```text
//! <folder>/group.json          owner-signed: id, epoch, body = XChaCha(VK, {name, kind, members[]})
//! <folder>/keys/<fp>.json      owner-signed: VK sealed to each member's X25519 key
//! <folder>/records/<fp>-<dev>.opsnap
//!                              author-signed: XChaCha(VK, every item row of the vault)
//! ```
//! * The local vault of a group has the group's id and the group key (VK) as its vault
//!   key, so item ciphertext is identical for every member and is copied verbatim.
//! * Each device writes only its own snapshot file (no write conflicts in cloud
//!   folders) and merges the others' rows: newest version wins, deletions travel as
//!   tombstones.
//! * Roles are enforced with signatures: only the owner can change members or keys;
//!   snapshots from "viewer" members, from non-members or with a bad signature are
//!   ignored.
//! * Removing a member rotates VK (new epoch): the removed person keeps what they
//!   already had but can't read anything written afterwards.

use std::path::{Path, PathBuf};

use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;
use zeroize::Zeroizing;

use crate::crypto::{self, Key};
use crate::error::{Error, Result};
use crate::model::{GroupLink, Vault, VaultData};
use crate::now_unix;
use crate::sharing::{Contact, Identity, seal_to};
use crate::store::{Session, aad_item, aad_vault, aad_vault_key, parse_uuid, set_meta};

pub const ROLE_OWNER: &str = "owner";
pub const ROLE_MEMBER: &str = "member";
pub const ROLE_VIEWER: &str = "viewer";
pub const KINDS: &[&str] = &["family", "work", "friends", "other"];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Member {
    pub contact: Contact,
    pub role: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Body {
    name: String,
    kind: String,
    members: Vec<Member>,
}

#[derive(Serialize, Deserialize)]
struct Manifest {
    v: u32,
    id: Uuid,
    #[serde(with = "crate::sync::b64")]
    owner: Vec<u8>,
    epoch: u32,
    #[serde(with = "crate::sync::b64")]
    body: Vec<u8>,
    #[serde(with = "crate::sync::b64")]
    sig: Vec<u8>,
}

#[derive(Serialize, Deserialize)]
struct KeyFile {
    epoch: u32,
    #[serde(with = "crate::sync::b64")]
    sealed: Vec<u8>,
    #[serde(with = "crate::sync::b64")]
    sig: Vec<u8>,
}

#[derive(Serialize, Deserialize)]
struct Snapshot {
    epoch: u32,
    author: String,
    written: i64,
    #[serde(with = "crate::sync::b64")]
    ct: Vec<u8>,
    #[serde(with = "crate::sync::b64")]
    sig: Vec<u8>,
}

#[derive(Serialize, Deserialize)]
struct Row {
    id: Uuid,
    version: i64,
    created_at: i64,
    updated_at: i64,
    deleted: bool,
    #[serde(with = "crate::sync::b64")]
    data: Vec<u8>,
}

/// What a folder contains, shown before joining.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupPreview {
    pub id: Uuid,
    pub name: String,
    pub kind: String,
    pub owner: Contact,
    pub members: Vec<Member>,
    /// This account has a key in the folder (the owner added it).
    pub invited: bool,
    pub already_joined: bool,
}

/// Members and state of a group, for the UI.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupInfo {
    pub vault_id: Uuid,
    pub name: String,
    pub kind: String,
    pub folder: String,
    pub role: String,
    pub owner: Contact,
    pub members: Vec<Member>,
    pub folder_ok: bool,
}

#[derive(Debug, Default, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupSyncStats {
    pub applied: usize,
    pub written: bool,
    /// This account is no longer a member: the local copy was removed.
    pub removed: bool,
}

fn aad_body(id: &Uuid, epoch: u32) -> Vec<u8> {
    format!("op/v1/group|{id}|{epoch}").into_bytes()
}
fn aad_key(id: &Uuid, epoch: u32) -> Vec<u8> {
    format!("op/v1/group-key|{id}|{epoch}").into_bytes()
}
fn aad_snap(id: &Uuid, epoch: u32, fp: &str) -> Vec<u8> {
    format!("op/v1/group-snap|{id}|{epoch}|{fp}").into_bytes()
}
fn signed(parts: &[&[u8]]) -> Vec<u8> {
    let mut out = Vec::new();
    for p in parts {
        out.extend_from_slice(&(p.len() as u64).to_le_bytes());
        out.extend_from_slice(p);
    }
    out
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d).map_err(io)?;
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, bytes).map_err(io)?;
    std::fs::rename(&tmp, path).map_err(io)
}
fn io(e: std::io::Error) -> Error {
    Error::InvalidParams(format!("group folder: {e}"))
}
fn read_json<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T> {
    serde_json::from_slice(&std::fs::read(path).map_err(io)?).map_err(Error::from)
}

fn owner_contact(m: &Manifest, body: &Body) -> Result<Contact> {
    body.members
        .iter()
        .find(|x| x.role == ROLE_OWNER && x.contact.ed25519.as_slice() == m.owner.as_slice())
        .map(|x| x.contact.clone())
        .ok_or(Error::Integrity)
}

fn verify_manifest(m: &Manifest) -> Result<()> {
    let owner: [u8; 32] = m.owner.as_slice().try_into().map_err(|_| Error::Integrity)?;
    let c = Contact { name: String::new(), x25519: [0; 32], ed25519: owner };
    let msg = signed(&[b"op/v1/group-manifest", m.id.as_bytes(), &m.epoch.to_le_bytes(), &m.body]);
    if m.v != 1 || !c.verify(&msg, &m.sig) {
        return Err(Error::Integrity);
    }
    Ok(())
}

fn open_body(m: &Manifest, vk: &Key) -> Result<Body> {
    let b: Body = serde_json::from_slice(&crypto::open(vk, &aad_body(&m.id, m.epoch), &m.body)?)?;
    owner_contact(m, &b)?;
    Ok(b)
}

struct Folder(PathBuf);

impl Folder {
    fn manifest(&self) -> PathBuf {
        self.0.join("group.json")
    }
    fn key(&self, fp: &str) -> PathBuf {
        self.0.join("keys").join(format!("{fp}.json"))
    }
    fn records(&self) -> PathBuf {
        self.0.join("records")
    }
}

/// Writes group.json and the key files of `members` for `vk` at `epoch`.
fn publish(folder: &Folder, id: Uuid, epoch: u32, vk: &Key, body: &Body, owner: &Identity) -> Result<()> {
    let ct = crypto::seal(vk, &aad_body(&id, epoch), &serde_json::to_vec(body)?)?;
    let owner_pub = owner_contact_of(body)?.ed25519.to_vec();
    let sig = owner.sign(&signed(&[b"op/v1/group-manifest", id.as_bytes(), &epoch.to_le_bytes(), &ct])).to_vec();
    for m in &body.members {
        let fp = m.contact.fingerprint();
        let sealed = seal_to(&m.contact, &aad_key(&id, epoch), vk.as_bytes())?;
        let ksig = owner.sign(&signed(&[b"op/v1/group-key", id.as_bytes(), &epoch.to_le_bytes(), fp.as_bytes(), &sealed])).to_vec();
        write_atomic(&folder.key(&fp), &serde_json::to_vec(&KeyFile { epoch, sealed, sig: ksig })?)?;
    }
    // Key files of people who are no longer members.
    if let Ok(dir) = std::fs::read_dir(folder.0.join("keys")) {
        let keep: Vec<String> = body.members.iter().map(|m| format!("{}.json", m.contact.fingerprint())).collect();
        for e in dir.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if !keep.contains(&name) {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }
    write_atomic(&folder.manifest(), &serde_json::to_vec_pretty(&Manifest { v: 1, id, owner: owner_pub, epoch, body: ct, sig })?)
}

fn owner_contact_of(body: &Body) -> Result<&Contact> {
    body.members.iter().find(|m| m.role == ROLE_OWNER).map(|m| &m.contact).ok_or(Error::Integrity)
}

/// Opens this account's key file for `epoch`, checking the owner's signature.
fn my_key(folder: &Folder, id: &Uuid, epoch: u32, owner_ed: &[u8], me: &Identity, my_fp: &str) -> Result<Option<Key>> {
    let path = folder.key(my_fp);
    if !path.exists() {
        return Ok(None);
    }
    let kf: KeyFile = read_json(&path)?;
    if kf.epoch != epoch {
        return Ok(None);
    }
    let owner = Contact { name: String::new(), x25519: [0; 32], ed25519: owner_ed.try_into().map_err(|_| Error::Integrity)? };
    if !owner.verify(&signed(&[b"op/v1/group-key", id.as_bytes(), &epoch.to_le_bytes(), my_fp.as_bytes(), &kf.sealed]), &kf.sig) {
        return Err(Error::Integrity);
    }
    let raw = me.open(&aad_key(id, epoch), &kf.sealed)?;
    Ok(Some(Key::from_slice(&raw)?))
}

impl Session {
    fn group_of(&self, vault_id: Uuid) -> Result<(Vault, GroupLink)> {
        let v = self.list_vaults()?.into_iter().find(|v| v.id == vault_id).ok_or_else(|| Error::NotFound("vault".into()))?;
        let g = v.data.group.clone().ok_or_else(|| Error::InvalidParams("not a group".into()))?;
        Ok((v, g))
    }

    /// Creates a vault with a given id and key (groups use the group's).
    fn create_vault_with(&mut self, id: Uuid, key: Key, data: VaultData) -> Result<Vault> {
        let wrapped = crypto::seal(&self.account_key, &aad_vault_key(&id), key.as_bytes())?;
        let blob = crypto::seal(&key, &aad_vault(&id), &serde_json::to_vec(&data)?)?;
        let now = now_unix();
        let tx = self.conn().unchecked_transaction()?;
        let rev = self.next_revision()?;
        let ver = self.next_version()?;
        tx.execute(
            "INSERT INTO vaults(id, wrapped_key, data, created_at, updated_at, revision, version) VALUES (?1, ?2, ?3, ?4, ?4, ?5, ?6)
             ON CONFLICT(id) DO UPDATE SET wrapped_key = excluded.wrapped_key, data = excluded.data, updated_at = excluded.updated_at,
               revision = excluded.revision, deleted = 0, version = excluded.version",
            params![id.to_string(), wrapped, blob, now, rev, ver],
        )?;
        self.update_manifest()?;
        tx.commit()?;
        self.vault_keys.insert(id, key);
        Ok(Vault { id, created_at: now, updated_at: now, revision: rev, data })
    }

    /// Re-encrypts a vault (and its items) under a new key.
    fn rekey_vault(&mut self, id: Uuid, key: Key) -> Result<()> {
        let old = self.vault_key(&id)?;
        let mut rows = Vec::new();
        {
            let mut stmt = self.conn().prepare("SELECT id, data, version FROM items WHERE vault_id = ?1 AND deleted = 0")?;
            let it = stmt.query_map([id.to_string()], |r| Ok((r.get::<_, String>(0)?, r.get::<_, Vec<u8>>(1)?, r.get::<_, i64>(2)?)))?;
            for r in it {
                let (iid, data, version) = r?;
                let item = parse_uuid(&iid)?;
                let plain = crypto::open(old, &aad_item(&id, &item), &data)?;
                rows.push((iid, crypto::seal(&key, &aad_item(&id, &item), &plain)?, version));
            }
        }
        let vdata: Vec<u8> = self.conn().query_row("SELECT data FROM vaults WHERE id = ?1", [id.to_string()], |r| r.get(0))?;
        let vplain = crypto::open(old, &aad_vault(&id), &vdata)?;
        let tx = self.conn().unchecked_transaction()?;
        for (iid, data, version) in &rows {
            // +1 (not "now"): the content did not change, so a newer edit or deletion
            // made elsewhere must still win, while this device's other copies (LAN
            // sync) still pick up the re-encrypted row.
            let rev = self.next_revision()?;
            tx.execute("UPDATE items SET data = ?2, revision = ?3, version = ?4 WHERE id = ?1", params![iid, data, rev, version + 1])?;
        }
        let rev = self.next_revision()?;
        let ver = self.next_version()?;
        tx.execute(
            "UPDATE vaults SET wrapped_key = ?2, data = ?3, revision = ?4, version = ?5 WHERE id = ?1",
            params![id.to_string(), crypto::seal(&self.account_key, &aad_vault_key(&id), key.as_bytes())?, crypto::seal(&key, &aad_vault(&id), &vplain)?, rev, ver],
        )?;
        self.update_manifest()?;
        tx.commit()?;
        self.vault_keys.insert(id, key);
        Ok(())
    }

    /// Creates a group whose data is kept in `folder` (which the members share).
    pub fn group_create(&mut self, name: &str, kind: &str, folder: &Path, my_name: &str) -> Result<Vault> {
        let name = name.trim();
        if name.is_empty() || !KINDS.contains(&kind) {
            return Err(Error::InvalidParams("group name and kind".into()));
        }
        let me = self.identity()?;
        let id = Uuid::new_v4();
        let dir = folder.join(format!("OpenPassword - {} ({})", sanitize(name), &id.to_string()[..8]));
        let f = Folder(dir.clone());
        let vk = Key::generate()?;
        let owner = me.public(my_name);
        let body = Body { name: name.into(), kind: kind.into(), members: vec![Member { contact: owner.clone(), role: ROLE_OWNER.into() }] };
        publish(&f, id, 1, &vk, &body, &me)?;
        let link = GroupLink { kind: kind.into(), folder: dir.display().to_string(), role: ROLE_OWNER.into(), owner, epoch: 1 };
        self.create_vault_with(id, vk, VaultData { name: name.into(), icon: None, safe_for_travel: false, group: Some(link) })
    }

    /// Members and state of a group vault.
    pub fn group_info(&self, vault_id: Uuid) -> Result<GroupInfo> {
        let (v, g) = self.group_of(vault_id)?;
        let f = Folder(PathBuf::from(&g.folder));
        let body = read_json::<Manifest>(&f.manifest()).ok().filter(|m| verify_manifest(m).is_ok() && m.epoch == g.epoch).and_then(|m| open_body(&m, self.vault_key(&vault_id).ok()?).ok());
        Ok(GroupInfo {
            vault_id,
            name: v.data.name.clone(),
            kind: g.kind.clone(),
            folder: g.folder.clone(),
            role: g.role.clone(),
            owner: g.owner.clone(),
            folder_ok: body.is_some(),
            members: body.map(|b| b.members).unwrap_or_default(),
        })
    }

    fn owner_body(&self, vault_id: Uuid) -> Result<(GroupLink, Folder, Body, Identity)> {
        let (_, g) = self.group_of(vault_id)?;
        if g.role != ROLE_OWNER {
            return Err(Error::InvalidParams("only the group owner can do this".into()));
        }
        let f = Folder(PathBuf::from(&g.folder));
        let m: Manifest = read_json(&f.manifest())?;
        verify_manifest(&m)?;
        let body = open_body(&m, self.vault_key(&vault_id)?)?;
        Ok((g, f, body, self.identity()?))
    }

    /// Adds (or changes the role of) a member. Owner only.
    pub fn group_set_member(&mut self, vault_id: Uuid, contact: Contact, role: &str) -> Result<()> {
        if role != ROLE_MEMBER && role != ROLE_VIEWER {
            return Err(Error::InvalidParams("role".into()));
        }
        let (g, f, mut body, me) = self.owner_body(vault_id)?;
        let fp = contact.fingerprint();
        if body.members.iter().any(|m| m.role == ROLE_OWNER && m.contact.fingerprint() == fp) {
            return Err(Error::InvalidParams("the owner's role can't change".into()));
        }
        body.members.retain(|m| m.contact.fingerprint() != fp);
        body.members.push(Member { contact, role: role.into() });
        if body.members.len() > 100 {
            return Err(Error::InvalidParams("too many members".into()));
        }
        let vk = Key::from_slice(self.vault_key(&vault_id)?.as_bytes())?;
        publish(&f, vault_id, g.epoch, &vk, &body, &me)
    }

    /// Removes a member and rotates the group key. Owner only.
    pub fn group_remove_member(&mut self, vault_id: Uuid, fingerprint: &str) -> Result<()> {
        let (mut g, f, mut body, me) = self.owner_body(vault_id)?;
        let before = body.members.len();
        body.members.retain(|m| m.role == ROLE_OWNER || m.contact.fingerprint() != fingerprint);
        if body.members.len() == before {
            return Err(Error::NotFound("member".into()));
        }
        let vk = Key::generate()?;
        g.epoch += 1;
        self.rekey_vault(vault_id, Key::from_slice(vk.as_bytes())?)?;
        publish(&f, vault_id, g.epoch, &vk, &body, &me)?;
        self.set_group_link(vault_id, g)?;
        // Snapshots of the old epoch can't be read by anyone any more.
        if let Ok(dir) = std::fs::read_dir(f.records()) {
            for e in dir.flatten() {
                if let Ok(s) = read_json::<Snapshot>(&e.path()) && s.epoch < self.group_of(vault_id)?.1.epoch {
                    let _ = std::fs::remove_file(e.path());
                }
            }
        }
        self.group_sync(vault_id)?;
        Ok(())
    }

    fn set_group_link(&mut self, vault_id: Uuid, link: GroupLink) -> Result<()> {
        let (v, _) = self.group_of(vault_id)?;
        self.update_vault(vault_id, VaultData { group: Some(link), ..v.data })
    }

    /// Reads a group folder before joining it.
    pub fn group_inspect(&self, folder: &Path) -> Result<GroupPreview> {
        let f = Folder(folder.to_path_buf());
        let m: Manifest = read_json(&f.manifest()).map_err(|_| Error::InvalidParams("no OpenPassword group in this folder".into()))?;
        verify_manifest(&m)?;
        let me = self.identity()?;
        let fp = me.public("").fingerprint();
        let already = self.list_vaults()?.iter().any(|v| v.id == m.id);
        let Some(vk) = my_key(&f, &m.id, m.epoch, &m.owner, &me, &fp)? else {
            return Ok(GroupPreview { id: m.id, name: String::new(), kind: String::new(), owner: Contact { name: String::new(), x25519: [0; 32], ed25519: m.owner.as_slice().try_into().map_err(|_| Error::Integrity)? }, members: Vec::new(), invited: false, already_joined: already });
        };
        let body = open_body(&m, &vk)?;
        Ok(GroupPreview { id: m.id, name: body.name.clone(), kind: body.kind.clone(), owner: owner_contact(&m, &body)?, members: body.members, invited: true, already_joined: already })
    }

    /// Joins the group in `folder`. `owner_ed25519` is the owner key the user
    /// confirmed (from the preview / safety code), so a swapped folder is refused.
    pub fn group_join(&mut self, folder: &Path, owner_ed25519: &[u8; 32]) -> Result<Vault> {
        let f = Folder(folder.to_path_buf());
        let m: Manifest = read_json(&f.manifest())?;
        verify_manifest(&m)?;
        if m.owner.as_slice() != owner_ed25519 {
            return Err(Error::Integrity);
        }
        let me = self.identity()?;
        let fp = me.public("").fingerprint();
        let vk = my_key(&f, &m.id, m.epoch, &m.owner, &me, &fp)?.ok_or_else(|| Error::InvalidParams("not invited".into()))?;
        let body = open_body(&m, &vk)?;
        let role = body.members.iter().find(|x| x.contact.fingerprint() == fp).map(|x| x.role.clone()).ok_or(Error::Integrity)?;
        let link = GroupLink { kind: body.kind.clone(), folder: folder.display().to_string(), role, owner: owner_contact(&m, &body)?, epoch: m.epoch };
        let v = self.create_vault_with(m.id, vk, VaultData { name: body.name, icon: None, safe_for_travel: false, group: Some(link) })?;
        self.group_sync(m.id)?;
        Ok(v)
    }

    /// Leaves a group: removes this device's snapshot and the local copy.
    pub fn group_leave(&mut self, vault_id: Uuid) -> Result<()> {
        let (_, g) = self.group_of(vault_id)?;
        let fp = self.identity()?.public("").fingerprint();
        let dev = self.device_id()?.to_string();
        let _ = std::fs::remove_file(Folder(PathBuf::from(&g.folder)).records().join(format!("{fp}-{}.opsnap", &dev[..8])));
        self.delete_vault(vault_id)
    }

    /// Exchanges changes with the group folder.
    pub fn group_sync(&mut self, vault_id: Uuid) -> Result<GroupSyncStats> {
        let (_, mut g) = self.group_of(vault_id)?;
        let f = Folder(PathBuf::from(&g.folder));
        let m: Manifest = read_json(&f.manifest())?;
        verify_manifest(&m)?;
        if m.id != vault_id || m.owner.as_slice() != g.owner.ed25519.as_slice() {
            return Err(Error::Integrity);
        }
        let me = self.identity()?;
        let fp = me.public("").fingerprint();
        let mut stats = GroupSyncStats::default();
        if m.epoch < g.epoch {
            return Err(Error::Integrity); // rolled-back manifest
        }
        if m.epoch > g.epoch {
            match my_key(&f, &vault_id, m.epoch, &m.owner, &me, &fp)? {
                Some(vk) => {
                    self.rekey_vault(vault_id, vk)?;
                    g.epoch = m.epoch;
                    self.set_group_link(vault_id, g.clone())?;
                }
                None => {
                    self.delete_vault(vault_id)?;
                    stats.removed = true;
                    return Ok(stats);
                }
            }
        }
        let vk = Key::from_slice(self.vault_key(&vault_id)?.as_bytes())?;
        let body = open_body(&m, &vk)?;
        let Some(mine) = body.members.iter().find(|x| x.contact.fingerprint() == fp) else {
            self.delete_vault(vault_id)?;
            stats.removed = true;
            return Ok(stats);
        };
        if mine.role != g.role {
            g.role = mine.role.clone();
            self.set_group_link(vault_id, g.clone())?;
        }

        // Merge the snapshots of the members allowed to write.
        let mut incoming = Vec::new();
        if let Ok(dir) = std::fs::read_dir(f.records()) {
            for e in dir.flatten() {
                let Ok(s) = read_json::<Snapshot>(&e.path()) else { continue };
                let Some(author) = body.members.iter().find(|x| x.contact.fingerprint() == s.author) else { continue };
                if author.role == ROLE_VIEWER || s.epoch != g.epoch {
                    continue;
                }
                let msg = signed(&[b"op/v1/group-snap", vault_id.as_bytes(), &s.epoch.to_le_bytes(), s.author.as_bytes(), &s.ct]);
                if !author.contact.verify(&msg, &s.sig) {
                    continue;
                }
                let Ok(pt) = crypto::open(&vk, &aad_snap(&vault_id, s.epoch, &s.author), &s.ct) else { continue };
                if let Ok(rows) = serde_json::from_slice::<Vec<Row>>(&pt) {
                    incoming.extend(rows);
                }
            }
        }
        stats.applied = self.group_apply(vault_id, &vk, incoming)?;

        // Write our snapshot (viewers don't write).
        if g.role != ROLE_VIEWER {
            let rows = self.group_rows(vault_id)?;
            let json = Zeroizing::new(serde_json::to_vec(&rows)?);
            let hash = data_encoding::HEXLOWER.encode(&Sha256::digest([&g.epoch.to_le_bytes()[..], &json[..]].concat()));
            let dev = self.device_id()?.to_string();
            let path = f.records().join(format!("{fp}-{}.opsnap", &dev[..8]));
            let last = self.cache_blob(&format!("group-snap:{vault_id}"))?.map(|b| String::from_utf8_lossy(&b).to_string());
            if last.as_deref() != Some(hash.as_str()) || !path.exists() {
                let ct = crypto::seal(&vk, &aad_snap(&vault_id, g.epoch, &fp), &json)?;
                let sig = me.sign(&signed(&[b"op/v1/group-snap", vault_id.as_bytes(), &g.epoch.to_le_bytes(), fp.as_bytes(), &ct])).to_vec();
                write_atomic(&path, &serde_json::to_vec(&Snapshot { epoch: g.epoch, author: fp.clone(), written: now_unix(), ct, sig })?)?;
                self.set_cache_blob(&format!("group-snap:{vault_id}"), hash.as_bytes())?;
                stats.written = true;
            }
        }
        Ok(stats)
    }

    fn group_rows(&self, vault_id: Uuid) -> Result<Vec<Row>> {
        let mut stmt = self.conn().prepare("SELECT id, version, created_at, updated_at, deleted, data FROM items WHERE vault_id = ?1")?;
        let it = stmt.query_map([vault_id.to_string()], |r| {
            Ok((r.get::<_, String>(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get::<_, i64>(4)? != 0, r.get::<_, Vec<u8>>(5)?))
        })?;
        let mut out = Vec::new();
        for row in it {
            let (id, version, created_at, updated_at, deleted, data) = row?;
            out.push(Row { id: parse_uuid(&id)?, version, created_at, updated_at, deleted, data });
        }
        Ok(out)
    }

    fn group_apply(&mut self, vault_id: Uuid, vk: &Key, rows: Vec<Row>) -> Result<usize> {
        let tx = self.conn().unchecked_transaction()?;
        let mut applied = 0;
        let mut max_seen = 0;
        for r in rows {
            if r.deleted != r.data.is_empty() || (!r.deleted && crypto::open(vk, &aad_item(&vault_id, &r.id), &r.data).is_err()) {
                continue;
            }
            let local: Option<(String, i64, Vec<u8>)> = tx
                .query_row("SELECT vault_id, version, data FROM items WHERE id = ?1", [r.id.to_string()], |x| Ok((x.get(0)?, x.get(1)?, x.get(2)?)))
                .optional()?;
            match &local {
                // An item id living in another vault is never taken over by a group.
                Some((v, _, _)) if v != &vault_id.to_string() => continue,
                Some((_, ver, data)) if (r.version, &r.data) <= (*ver, data) => continue,
                _ => {}
            }
            max_seen = max_seen.max(r.version);
            let rev = self.next_revision()?;
            tx.execute(
                "INSERT INTO items(id, vault_id, data, created_at, updated_at, revision, deleted, version) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
                 ON CONFLICT(id) DO UPDATE SET data = excluded.data, created_at = excluded.created_at, updated_at = excluded.updated_at,
                   revision = excluded.revision, deleted = excluded.deleted, version = excluded.version",
                params![r.id.to_string(), vault_id.to_string(), r.data, r.created_at, r.updated_at, rev, r.deleted as i64, r.version],
            )?;
            applied += 1;
        }
        if max_seen > self.clock()? {
            set_meta(&tx, "clock", &max_seen.to_le_bytes())?;
        }
        if applied > 0 {
            self.update_manifest()?;
        }
        tx.commit()?;
        Ok(applied)
    }

    /// Ids of the group vaults on this device.
    pub fn group_vaults(&self) -> Result<Vec<Uuid>> {
        Ok(self.list_vaults()?.into_iter().filter(|v| v.data.group.is_some()).map(|v| v.id).collect())
    }
}

fn sanitize(name: &str) -> String {
    name.chars().map(|c| if c.is_alphanumeric() || c == ' ' || c == '-' || c == '_' { c } else { '_' }).take(40).collect()
}
