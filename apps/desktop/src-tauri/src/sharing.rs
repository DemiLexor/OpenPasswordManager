//! Sharing commands: contact card, contacts, one-off item shares (`.opshare`) and
//! groups synced through a shared folder (see `op_core::sharing` / `op_core::groups`).

use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;

use op_core::groups::GroupInfo;
use op_core::model::ItemData;
use op_core::sharing::{self, Contact, ShareTo};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_dialog::DialogExt;
use uuid::Uuid;

use crate::{AppState, CmdResult, VaultState, err, with_session, with_visible};

const CONTACTS: &str = "contacts";

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SavedContact {
    pub contact: Contact,
    pub added: i64,
}

/// A share opened and waiting for the user to pick where to import it.
struct PendingShare {
    items: Vec<ItemData>,
}
static PENDING_SHARE: Mutex<Option<PendingShare>> = Mutex::new(None);
static PENDING_FILE: Mutex<Option<Vec<u8>>> = Mutex::new(None);
static PENDING_GROUP: Mutex<Option<PathBuf>> = Mutex::new(None);

pub fn clear_pending() {
    *PENDING_SHARE.lock().unwrap() = None;
    *PENDING_FILE.lock().unwrap() = None;
    *PENDING_GROUP.lock().unwrap() = None;
}

fn my_name(state: &AppState) -> String {
    let n = state.lock().settings.profile_name.clone();
    if n.trim().is_empty() { std::env::var("USERNAME").unwrap_or_else(|_| "OpenPassword".into()) } else { n }
}

fn load_contacts(s: &op_core::Session) -> op_core::Result<Vec<SavedContact>> {
    Ok(s.cache_blob(CONTACTS)?.and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default())
}
fn save_contacts(s: &op_core::Session, list: &[SavedContact]) -> op_core::Result<()> {
    s.set_cache_blob(CONTACTS, &serde_json::to_vec(list)?)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Me {
    name: String,
    card: String,
    fingerprint: String,
}

#[tauri::command]
pub fn sharing_me(state: State<'_, AppState>) -> CmdResult<Me> {
    let name = my_name(&state);
    with_session(&state, |s| {
        let c = s.identity()?.public(&name);
        Ok(Me { card: c.card(), fingerprint: c.fingerprint(), name: c.name })
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContactView {
    name: String,
    fingerprint: String,
    safety_code: String,
    added: i64,
    card: String,
}

fn view(me: &Contact, c: &SavedContact) -> ContactView {
    ContactView { name: c.contact.name.clone(), fingerprint: c.contact.fingerprint(), safety_code: sharing::safety_code(me, &c.contact), added: c.added, card: c.contact.card() }
}

#[tauri::command]
pub fn contacts_list(state: State<'_, AppState>) -> CmdResult<Vec<ContactView>> {
    with_session(&state, |s| {
        let me = s.identity()?.public("");
        Ok(load_contacts(s)?.iter().map(|c| view(&me, c)).collect())
    })
}

/// Reads a contact card without saving it (to show the safety code first).
#[tauri::command]
pub fn contact_preview(state: State<'_, AppState>, card: String) -> CmdResult<ContactView> {
    let c = Contact::parse_card(&card)?;
    with_session(&state, |s| {
        let me = s.identity()?.public("");
        if me.ed25519 == c.ed25519 {
            return Err(op_core::Error::InvalidParams("that is your own card".into()));
        }
        Ok(view(&me, &SavedContact { contact: c, added: op_core::now_unix() }))
    })
}

#[tauri::command]
pub fn contact_add(state: State<'_, AppState>, card: String, name: Option<String>) -> CmdResult<ContactView> {
    let mut c = Contact::parse_card(&card)?;
    if let Some(n) = name.map(|n| n.trim().chars().take(64).collect::<String>()).filter(|n| !n.is_empty()) {
        c.name = n;
    }
    with_session(&state, |s| {
        let me = s.identity()?.public("");
        let mut list = load_contacts(s)?;
        list.retain(|x| x.contact.ed25519 != c.ed25519);
        let saved = SavedContact { contact: c, added: op_core::now_unix() };
        list.push(saved.clone());
        save_contacts(s, &list)?;
        Ok(view(&me, &saved))
    })
}

#[tauri::command]
pub fn contact_remove(state: State<'_, AppState>, fingerprint: String) -> CmdResult<()> {
    with_session(&state, |s| {
        let mut list = load_contacts(s)?;
        list.retain(|x| x.contact.fingerprint() != fingerprint);
        save_contacts(s, &list)
    })
}

fn contact_by_fp(s: &op_core::Session, fp: &str) -> op_core::Result<Contact> {
    load_contacts(s)?.into_iter().find(|c| c.contact.fingerprint() == fp).map(|c| c.contact).ok_or_else(|| op_core::Error::NotFound("contact".into()))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShareResult {
    code: Option<String>,
    path: String,
}

/// Shares items as a `.opshare` file: for anyone with the code (`to` = None) or for
/// one contact (`to` = fingerprint). `expires_days` = 0 means no expiry.
#[tauri::command]
pub async fn share_items(app: AppHandle, state: State<'_, AppState>, items: Vec<Uuid>, to: Option<String>, expires_days: u32) -> CmdResult<Option<ShareResult>> {
    let st = state.inner().clone();
    let name = my_name(&st);
    tauri::async_runtime::spawn_blocking(move || {
        let (identity_file, title) = with_visible(&st, |s, vis| {
            let mut data = Vec::new();
            for id in &items {
                let it = s.get_item(*id)?;
                crate::ensure_visible(vis, &it.vault_id)?;
                data.push(it.data.clone());
            }
            let identity = s.identity()?;
            let expires = (expires_days > 0).then(|| op_core::now_unix() + i64::from(expires_days.min(365)) * 86_400);
            let target = match &to {
                Some(fp) => Some(contact_by_fp(s, fp)?),
                None => None,
            };
            let out = sharing::share(&identity, &name, &data, target.as_ref().map_or(ShareTo::Code, ShareTo::Contact), expires)?;
            let title = if data.len() == 1 { data[0].title.clone() } else { format!("{} elementos", data.len()) };
            Ok((out, title))
        })?;
        let (bytes, code) = identity_file;
        let safe: String = title.chars().map(|c| if c.is_alphanumeric() || c == ' ' || c == '-' { c } else { '_' }).take(40).collect();
        let Some(path) = app.dialog().file().set_file_name(format!("{safe}.opshare")).add_filter("OpenPassword", &["opshare"]).blocking_save_file().and_then(|p| p.into_path().ok()) else {
            return Ok(None);
        };
        std::fs::write(&path, &bytes).map_err(|e| err("io", e.to_string()))?;
        Ok(Some(ShareResult { code: code.map(|c| c.display().to_string()), path: path.display().to_string() }))
    })
    .await
    .map_err(|e| err("internal", e.to_string()))?
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SharePreview {
    needs_code: bool,
    titles: Vec<String>,
    from: Option<String>,
    /// The sender is one of your saved contacts (its keys match).
    from_contact: bool,
    safety_code: Option<String>,
    expires: Option<i64>,
}

/// Picks a `.opshare` file. Returns `needsCode` when the code must be typed.
#[tauri::command]
pub async fn share_pick(app: AppHandle, state: State<'_, AppState>) -> CmdResult<Option<SharePreview>> {
    let st = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let Some(path) = app.dialog().file().add_filter("OpenPassword", &["opshare"]).blocking_pick_file().and_then(|p| p.into_path().ok()) else {
            return Ok(None);
        };
        let bytes = std::fs::read(&path).map_err(|e| err("io", e.to_string()))?;
        if bytes.len() > 20 * 1024 * 1024 {
            return Err(err("invalid_params", "file too large"));
        }
        let needs = sharing::needs_code(&bytes)?;
        *PENDING_FILE.lock().unwrap() = Some(bytes);
        if needs {
            return Ok(Some(SharePreview { needs_code: true, titles: Vec::new(), from: None, from_contact: false, safety_code: None, expires: None }));
        }
        open_pending(&st, None).map(Some)
    })
    .await
    .map_err(|e| err("internal", e.to_string()))?
}

fn open_pending(st: &AppState, code: Option<&str>) -> CmdResult<SharePreview> {
    let bytes = PENDING_FILE.lock().unwrap().clone().ok_or_else(|| err("not_found", "no share"))?;
    let (opened, contacts, me) = with_session(st, |s| Ok((sharing::open_share(&bytes, code, &s.identity()?)?, load_contacts(s)?, s.identity()?.public(""))))?;
    let from_contact = opened.from.as_ref().is_some_and(|f| contacts.iter().any(|c| c.contact.ed25519 == f.ed25519));
    let preview = SharePreview {
        needs_code: false,
        titles: opened.items.iter().map(|i| i.title.clone()).collect(),
        from: opened.from.as_ref().map(|f| f.name.clone()),
        from_contact,
        safety_code: opened.from.as_ref().map(|f| sharing::safety_code(&me, f)),
        expires: opened.expires,
    };
    *PENDING_SHARE.lock().unwrap() = Some(PendingShare { items: opened.items });
    Ok(preview)
}

#[tauri::command]
pub fn share_open_code(state: State<'_, AppState>, code: String) -> CmdResult<SharePreview> {
    open_pending(&state, Some(&code))
}

#[tauri::command]
pub fn share_import(app: AppHandle, state: State<'_, AppState>, vault_id: Uuid) -> CmdResult<usize> {
    let pending = PENDING_SHARE.lock().unwrap().take().ok_or_else(|| err("not_found", "no share"))?;
    *PENDING_FILE.lock().unwrap() = None;
    let n = with_visible(&state, |s, vis| {
        crate::ensure_visible(vis, &vault_id)?;
        crate::ensure_writable(s, &vault_id)?;
        s.create_items(pending.items.iter().map(|d| (vault_id, d.clone())).collect())
    })?;
    let _ = app.emit("vault-synced", ());
    Ok(n)
}

// ------------------------------------------------------------------ groups

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MemberView {
    name: String,
    fingerprint: String,
    role: String,
    ed25519: String,
}

impl MemberView {
    fn new(c: &Contact, role: &str) -> Self {
        Self { name: c.name.clone(), fingerprint: c.fingerprint(), role: role.into(), ed25519: data_encoding::HEXLOWER.encode(&c.ed25519) }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupView {
    vault_id: Uuid,
    name: String,
    kind: String,
    folder: String,
    role: String,
    owner: MemberView,
    members: Vec<MemberView>,
    folder_ok: bool,
}

impl From<GroupInfo> for GroupView {
    fn from(g: GroupInfo) -> Self {
        Self {
            vault_id: g.vault_id,
            name: g.name,
            kind: g.kind,
            folder: g.folder,
            role: g.role,
            owner: MemberView::new(&g.owner, op_core::groups::ROLE_OWNER),
            members: g.members.iter().map(|m| MemberView::new(&m.contact, &m.role)).collect(),
            folder_ok: g.folder_ok,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupPreviewView {
    name: String,
    kind: String,
    owner: MemberView,
    members: Vec<MemberView>,
    invited: bool,
    already_joined: bool,
    /// Compare it with the owner (in person or by phone) before joining.
    safety_code: Option<String>,
}

#[tauri::command]
pub fn groups_list(state: State<'_, AppState>) -> CmdResult<Vec<GroupView>> {
    with_session(&state, |s| s.group_vaults()?.into_iter().map(|id| s.group_info(id).map(GroupView::from)).collect())
}

/// Creates a group; asks for the shared folder that will hold its files.
#[tauri::command]
pub async fn group_create(app: AppHandle, state: State<'_, AppState>, name: String, kind: String) -> CmdResult<Option<GroupView>> {
    let st = state.inner().clone();
    let me = my_name(&st);
    tauri::async_runtime::spawn_blocking(move || {
        let Some(folder) = app.dialog().file().blocking_pick_folder().and_then(|p| p.into_path().ok()) else { return Ok(None) };
        let info = with_session(&st, |s| {
            let v = s.group_create(&name, &kind, &folder, &me)?;
            s.group_info(v.id)
        })?;
        let _ = app.emit("vault-synced", ());
        Ok(Some(info.into()))
    })
    .await
    .map_err(|e| err("internal", e.to_string()))?
}

#[tauri::command]
pub fn group_set_member(state: State<'_, AppState>, vault_id: Uuid, fingerprint: String, role: String) -> CmdResult<()> {
    with_session(&state, |s| {
        let c = contact_by_fp(s, &fingerprint)?;
        s.group_set_member(vault_id, c, &role)
    })
}

#[tauri::command]
pub async fn group_remove_member(state: State<'_, AppState>, vault_id: Uuid, fingerprint: String) -> CmdResult<()> {
    let st = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || with_session(&st, |s| s.group_remove_member(vault_id, &fingerprint)))
        .await
        .map_err(|e| err("internal", e.to_string()))?
}

/// Picks a shared folder and reads the group in it (before joining).
#[tauri::command]
pub async fn group_inspect(app: AppHandle, state: State<'_, AppState>) -> CmdResult<Option<GroupPreviewView>> {
    let st = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let Some(folder) = app.dialog().file().blocking_pick_folder().and_then(|p| p.into_path().ok()) else { return Ok(None) };
        let (preview, code) = with_session(&st, |s| {
            let p = s.group_inspect(&folder)?;
            let me = s.identity()?.public("");
            let code = p.invited.then(|| sharing::safety_code(&me, &p.owner));
            Ok((p, code))
        })?;
        *PENDING_GROUP.lock().unwrap() = Some(folder);
        Ok(Some(GroupPreviewView {
            name: preview.name,
            kind: preview.kind,
            owner: MemberView::new(&preview.owner, op_core::groups::ROLE_OWNER),
            members: preview.members.iter().map(|m| MemberView::new(&m.contact, &m.role)).collect(),
            invited: preview.invited,
            already_joined: preview.already_joined,
            safety_code: code,
        }))
    })
    .await
    .map_err(|e| err("internal", e.to_string()))?
}

#[tauri::command]
pub async fn group_join(app: AppHandle, state: State<'_, AppState>, owner: String) -> CmdResult<GroupView> {
    let folder = PENDING_GROUP.lock().unwrap().take().ok_or_else(|| err("not_found", "no folder"))?;
    let owner: [u8; 32] = data_encoding::HEXLOWER.decode(owner.as_bytes()).ok().and_then(|b| b.try_into().ok()).ok_or_else(|| err("invalid_params", "owner"))?;
    let st = state.inner().clone();
    let info = tauri::async_runtime::spawn_blocking(move || {
        with_session(&st, |s| {
            let v = s.group_join(&folder, &owner)?;
            s.group_info(v.id)
        })
    })
    .await
    .map_err(|e| err("internal", e.to_string()))??;
    let _ = app.emit("vault-synced", ());
    Ok(info.into())
}

#[tauri::command]
pub fn group_leave(app: AppHandle, state: State<'_, AppState>, vault_id: Uuid) -> CmdResult<()> {
    with_session(&state, |s| s.group_leave(vault_id))?;
    let _ = app.emit("vault-synced", ());
    Ok(())
}

#[tauri::command]
pub async fn group_sync_now(app: AppHandle, state: State<'_, AppState>) -> CmdResult<usize> {
    let st = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || Ok(sync_all(&app, &st)))
        .await
        .map_err(|e| err("internal", e.to_string()))?
}

/// Syncs every group with its folder. Returns how many rows changed here.
fn sync_all(app: &AppHandle, state: &AppState) -> usize {
    let mut changed = 0;
    let mut removed = false;
    {
        let mut g = state.lock();
        let VaultState::Unlocked(s) = &mut g.state else { return 0 };
        let Ok(ids) = s.group_vaults() else { return 0 };
        for id in ids {
            if let Ok(st) = s.group_sync(id) {
                changed += st.applied;
                removed |= st.removed;
            }
        }
    }
    if changed > 0 || removed {
        let _ = app.emit("vault-synced", ());
    }
    changed
}

/// Background sync of the groups every 30 s while unlocked (without counting as
/// user activity, so it never keeps the vault from auto-locking).
pub fn spawn_sync(app: AppHandle) {
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_secs(30));
        let state = app.state::<AppState>().inner().clone();
        if matches!(state.lock().state, VaultState::Unlocked(_)) {
            sync_all(&app, &state);
        }
    });
}
