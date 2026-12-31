//! OpenPassword desktop backend (Tauri 2).
//!
//! Security model of this layer:
//! * The webview never touches keys or the vault file; it only calls the commands
//!   below. Bulk listings are **redacted** (no passwords, OTP secrets, notes or
//!   concealed fields); full secrets are returned one item at a time on demand.
//! * The webview cannot navigate away from the bundled UI or open new windows,
//!   and runs in incognito mode (no autofill/caches written to disk).
//! * Auto-lock runs here (not in JS): inactivity, Windows session lock, system
//!   suspend and (optionally) minimise.

mod access;
mod account;
mod attachments;
mod breach;
mod cli_server;
mod browser;
mod clipboard;
mod hello;
mod icons;
mod keychain;
mod lan;
mod pipe;
pub mod native_host;
mod settings;
mod sharing;
mod ssh_agent;
mod system;
mod tools;
mod transfer;
mod travel;

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use op_core::crypto::KdfParams;
use op_core::generator::{self, GeneratorOptions};
use op_core::model::{Category, FieldKind, Item, ItemData, Vault, VaultData};
use op_core::totp::Totp;
use op_core::{Error as CoreError, SecretKey, Session, VaultFile, now_unix, watchtower};
use serde::Serialize;
use tauri::webview::NewWindowResponse;
use tauri::{AppHandle, Emitter, Manager, RunEvent, State, WebviewUrl, WebviewWindowBuilder};
use uuid::Uuid;
use zeroize::Zeroizing;

use settings::Settings;

const VAULT_FILE: &str = "vault.opvault";
const TICK: Duration = Duration::from_secs(3);

pub(crate) enum VaultState {
    /// No vault file exists yet (first run).
    Empty,
    Locked(VaultFile),
    Unlocked(Session),
    /// Temporarily taken out while a slow KDF runs on a worker thread.
    Busy,
}

impl VaultState {
    /// Locked state for the file at `path`, or `Empty` if it can't be opened.
    fn open_or_empty(path: &std::path::Path) -> VaultState {
        VaultFile::open(path).map_or(VaultState::Empty, VaultState::Locked)
    }
}

pub(crate) struct Inner {
    pub(crate) state: VaultState,
    pub(crate) last_activity: Instant,
    pub(crate) settings: Settings,
    /// Consecutive failed unlock attempts and when the next one is allowed.
    pub(crate) failed_unlocks: u32,
    pub(crate) retry_after: Option<Instant>,
    /// Parsed import waiting for the user's confirmation.
    pub(crate) pending_import: Option<transfer::PendingImport>,
    /// A 1Password sign-in waiting for its two-factor code (dropped on lock).
    pub(crate) pending_onepassword: Option<(op_1password::PendingTotp, String)>,
    /// Sync with the user's other devices on the local network.
    pub(crate) lan: lan::Lan,
    /// Password-protected export picked for import, waiting for its password.
    pub(crate) pending_export_file: Option<PathBuf>,
}

#[derive(Clone)]
pub(crate) struct AppState {
    pub(crate) inner: Arc<Mutex<Inner>>,
    pub(crate) vault_path: PathBuf,
    /// App local data folder (vault, settings, browser endpoint).
    pub(crate) data_dir: PathBuf,
    pub(crate) browser: Arc<browser::Browser>,
    pub(crate) backups_dir: PathBuf,
    settings_path: PathBuf,
}

impl AppState {
    pub(crate) fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|p| p.into_inner())
    }
}

/// Error codes the UI translates; never contains secrets.
#[derive(Debug, Serialize)]
pub(crate) struct CmdError {
    code: &'static str,
    message: String,
}

impl From<CoreError> for CmdError {
    fn from(e: CoreError) -> Self {
        let code = match &e {
            CoreError::InvalidCredentials => "invalid_credentials",
            CoreError::InvalidSecretKey => "invalid_secret_key",
            CoreError::Integrity => "integrity",
            CoreError::NotFound(_) => "not_found",
            CoreError::InvalidParams(_) => "invalid_params",
            CoreError::InvalidTotp(_) => "invalid_totp",
            CoreError::AlreadyExists => "already_exists",
            _ => "internal",
        };
        CmdError { code, message: e.to_string() }
    }
}

pub(crate) fn err(code: &'static str, message: impl Into<String>) -> CmdError {
    CmdError { code, message: message.into() }
}

pub(crate) type CmdResult<T> = Result<T, CmdError>;

/// Runs `f` with the unlocked session, refreshing the inactivity timer.
pub(crate) fn with_session<T>(state: &AppState, f: impl FnOnce(&mut Session) -> op_core::Result<T>) -> CmdResult<T> {
    let mut g = state.lock();
    g.last_activity = Instant::now();
    match &mut g.state {
        VaultState::Unlocked(s) => Ok(f(s)?),
        _ => Err(err("locked", "vault is locked")),
    }
}

pub(crate) fn lock_now(g: &mut Inner) -> bool {
    // A parsed-but-uncommitted import holds plaintext secrets: drop it too.
    g.pending_import = None;
    g.pending_onepassword = None;
    g.pending_export_file = None;
    g.lan.stop();
    access::clear_grants();
    sharing::clear_pending();
    if !matches!(g.state, VaultState::Unlocked(_)) {
        return false;
    }
    match std::mem::replace(&mut g.state, VaultState::Busy) {
        VaultState::Unlocked(s) => {
            g.state = VaultState::Locked(s.lock());
            true
        }
        other => {
            g.state = other;
            false
        }
    }
}

fn lock_and_notify(app: &AppHandle, state: &AppState) {
    if lock_now(&mut state.lock()) {
        let _ = app.emit("vault-locked", ());
    }
}

/// Like [`with_session`] but does not count as user activity (background sync must
/// not keep the vault from auto-locking).
pub(crate) fn with_session_quiet<T>(state: &AppState, f: impl FnOnce(&mut Session) -> op_core::Result<T>) -> CmdResult<T> {
    match &mut state.lock().state {
        VaultState::Unlocked(s) => Ok(f(s)?),
        _ => Err(err("locked", "vault is locked")),
    }
}

/// Turns LAN sync on (after pairing a device) and persists the choice.
pub(crate) fn enable_lan_setting(state: &AppState) {
    let mut g = state.lock();
    if g.settings.lan_sync {
        return;
    }
    g.settings.lan_sync = true;
    if let VaultState::Unlocked(s) = &g.state {
        let _ = s.set_settings_blob(&g.settings.to_vault());
    }
}

/// Starts LAN sync in the background once the caller has released the state lock.
fn start_lan_later(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        let st = app.state::<AppState>().inner().clone();
        if st.lock().settings.lan_sync {
            lan::start(&app, &st);
        }
    });
}

/// Vaults present on this device. Travel Mode removes hidden vaults from the file
/// itself (`op_core::travel`), so there is nothing left to filter here.
pub(crate) fn visible_vaults(s: &Session, _settings: &Settings) -> op_core::Result<Vec<Vault>> {
    s.list_vaults()
}

pub(crate) fn with_visible<T>(
    state: &AppState,
    f: impl FnOnce(&mut Session, &HashSet<Uuid>) -> op_core::Result<T>,
) -> CmdResult<T> {
    let mut g = state.lock();
    g.last_activity = Instant::now();
    let settings = g.settings.clone();
    match &mut g.state {
        VaultState::Unlocked(s) => {
            let ids: HashSet<Uuid> = visible_vaults(s, &settings)?.into_iter().map(|v| v.id).collect();
            Ok(f(s, &ids)?)
        }
        _ => Err(err("locked", "vault is locked")),
    }
}

/// Group vaults where this account is a "viewer" are read-only.
pub(crate) fn ensure_writable(s: &Session, vault: &Uuid) -> op_core::Result<()> {
    let read_only = s.list_vaults()?.iter().any(|v| v.id == *vault && v.data.group.as_ref().is_some_and(|g| g.role == op_core::groups::ROLE_VIEWER));
    if read_only { Err(CoreError::InvalidParams("read-only group".into())) } else { Ok(()) }
}

pub(crate) fn ensure_visible(ids: &HashSet<Uuid>, vault: &Uuid) -> op_core::Result<()> {
    if ids.contains(vault) { Ok(()) } else { Err(CoreError::NotFound("vault".into())) }
}

// ------------------------------------------------------------------ status / auth

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Status {
    state: &'static str,
    remembers_secret_key: bool,
    integrity_warning: bool,
    settings: Settings,
}

#[tauri::command]
fn status(state: State<'_, AppState>) -> Status {
    let g = state.lock();
    let (s, remembers, tampered) = match &g.state {
        VaultState::Empty => ("empty", false, false),
        VaultState::Locked(f) => ("locked", keychain::load(&f.account_id()).is_some(), false),
        VaultState::Unlocked(s) => ("unlocked", true, s.integrity_warning()),
        VaultState::Busy => ("busy", false, false),
    };
    Status { state: s, remembers_secret_key: remembers, integrity_warning: tampered, settings: g.settings.clone() }
}

/// Accepts the current vault contents after the user reviewed an integrity warning.
#[tauri::command]
fn acknowledge_integrity(state: State<'_, AppState>) -> CmdResult<()> {
    with_session(&state, |s| s.acknowledge_integrity())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Created {
    secret_key: String,
}

/// Loads the encrypted settings from the vault (secure defaults if absent) and
/// applies window-level protections.
pub(crate) fn adopt_vault_settings(app: &AppHandle, g: &mut Inner) {
    let VaultState::Unlocked(s) = &g.state else { return };
    let ui = g.settings.clone();
    let loaded = s.settings_blob().ok().flatten().and_then(|b| Settings::from_vault(&b, &ui));
    g.settings = match loaded {
        Some(st) => st,
        None => {
            let st = Settings { language: ui.language, appearance: ui.appearance, ..Default::default() };
            let _ = s.set_settings_blob(&st.to_vault());
            st
        }
    };
    // The vault file is the source of truth for Travel Mode.
    g.settings.travel_mode = s.travel_active();
    apply_window_settings(app, &g.settings);
    start_lan_later(app);
}

#[tauri::command]
async fn create_account(app: AppHandle, state: State<'_, AppState>, master_password: String) -> CmdResult<Created> {
    let master_password = Zeroizing::new(master_password);
    {
        let mut g = state.lock();
        if !matches!(g.state, VaultState::Empty) {
            return Err(err("already_exists", "a vault already exists"));
        }
        g.state = VaultState::Busy;
    }
    let path = state.vault_path.clone();
    let res = tauri::async_runtime::spawn_blocking(move || VaultFile::create(&path, &master_password, KdfParams::DEFAULT))
        .await
        .map_err(|e| err("internal", e.to_string()))?;

    let mut g = state.lock();
    match res {
        Ok((session, sk)) => {
            let display = sk.display();
            // Best effort: if the OS keychain is unavailable the user types the key on unlock.
            let _ = keychain::store(&session.account_id(), &sk);
            g.state = VaultState::Unlocked(session);
            g.last_activity = Instant::now();
            adopt_vault_settings(&app, &mut g);
            Ok(Created { secret_key: display.to_string() })
        }
        Err(e) => {
            g.state = VaultState::Empty;
            Err(e.into())
        }
    }
}

#[tauri::command]
async fn unlock(
    app: AppHandle,
    state: State<'_, AppState>,
    master_password: String,
    secret_key: Option<String>,
    remember: bool,
) -> CmdResult<()> {
    let master_password = Zeroizing::new(master_password);
    let secret_key = secret_key.map(Zeroizing::new);
    let file = {
        let mut g = state.lock();
        if let Some(wait) = g.retry_after.and_then(|t| t.checked_duration_since(Instant::now())) {
            return Err(err("throttled", (wait.as_secs() + 1).to_string()));
        }
        match std::mem::replace(&mut g.state, VaultState::Busy) {
            VaultState::Locked(f) => f,
            other => {
                g.state = other;
                return Err(err("not_locked", "vault is not locked"));
            }
        }
    };
    let account = file.account_id();
    let provided = secret_key.filter(|s| !s.trim().is_empty());
    let sk = match &provided {
        Some(text) => SecretKey::parse(text),
        None => keychain::load(&account).ok_or(CoreError::InvalidSecretKey),
    };
    let sk = match sk {
        Ok(sk) => sk,
        Err(e) => {
            state.lock().state = VaultState::Locked(file);
            return Err(if provided.is_none() { err("secret_key_required", "secret key required") } else { e.into() });
        }
    };

    let sk2 = sk.clone();
    let res = tauri::async_runtime::spawn_blocking(move || file.unlock(&master_password, &sk2))
        .await
        .map_err(|e| err("internal", e.to_string()))?;

    let mut g = state.lock();
    match res {
        Ok(session) => {
            if provided.is_some() && remember {
                let _ = keychain::store(&account, &sk);
            }
            hello::password_used(&state.data_dir, &account);
            on_unlocked(&app, &state, &mut g, session);
            Ok(())
        }
        Err(e) => Err(on_unlock_failed(&state, &mut g, e)),
    }
}

/// Common tail of every successful unlock (password, Windows Hello, recovery).
pub(crate) fn on_unlocked(app: &AppHandle, state: &AppState, g: &mut Inner, session: Session) {
    g.failed_unlocks = 0;
    g.retry_after = None;
    g.state = VaultState::Unlocked(session);
    g.last_activity = Instant::now();
    adopt_vault_settings(app, g);
    if let (true, VaultState::Unlocked(s)) = (g.settings.auto_backup, &g.state) {
        // Best effort; a failed snapshot (e.g. USB drive unplugged) must never
        // block access to the vault.
        for dir in g.settings.backup_dirs(&state.backups_dir) {
            let _ = transfer::auto_backup(s, &dir, false);
        }
    }
}

/// Common tail of a failed unlock: back-off and reopen the (consumed) file handle.
pub(crate) fn on_unlock_failed(state: &AppState, g: &mut Inner, e: CoreError) -> CmdError {
    if matches!(e, CoreError::InvalidCredentials) {
        // Exponential back-off after 3 failures: 5 s, 10 s, 20 s ... capped at 5 min.
        g.failed_unlocks += 1;
        if g.failed_unlocks >= 3 {
            let secs = (5u64 << (g.failed_unlocks - 3).min(6)).min(300);
            g.retry_after = Some(Instant::now() + Duration::from_secs(secs));
        }
    }
    g.state = match VaultFile::open(&state.vault_path) {
        Ok(f) => VaultState::Locked(f),
        Err(_) => VaultState::Empty,
    };
    e.into()
}

#[tauri::command]
fn lock(state: State<'_, AppState>) {
    lock_now(&mut state.lock());
}

/// Signals user activity in the UI (mouse/keyboard) to postpone auto-lock.
#[tauri::command]
fn activity(state: State<'_, AppState>) {
    state.lock().last_activity = Instant::now();
}

/// Removes the Secret Key from this computer's keychain.
#[tauri::command]
fn forget_secret_key(state: State<'_, AppState>) -> CmdResult<()> {
    let g = state.lock();
    let id = match &g.state {
        VaultState::Locked(f) => f.account_id(),
        VaultState::Unlocked(s) => s.account_id(),
        _ => return Err(err("not_found", "no vault")),
    };
    keychain::delete(&id).map_err(|e| err("keychain", e))
}

/// Reveals the Secret Key (Emergency Kit) after re-entering the master password.
#[tauri::command]
async fn reveal_secret_key(state: State<'_, AppState>, master_password: String) -> CmdResult<String> {
    let master_password = Zeroizing::new(master_password);
    let st = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        with_session(&st, |s| {
            let sk = keychain::load(&s.account_id()).ok_or(CoreError::InvalidSecretKey)?;
            s.verify_credentials(&master_password, &sk)?;
            Ok(sk.display().to_string())
        })
    })
    .await
    .map_err(|e| err("internal", e.to_string()))?
}

/// Changes the master password. Old automatic backups (which still open with the
/// old password) are destroyed and replaced by a fresh one.
#[tauri::command]
async fn change_master_password(state: State<'_, AppState>, current: String, new: String) -> CmdResult<()> {
    let (current, new) = (Zeroizing::new(current), Zeroizing::new(new));
    let st = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut g = st.lock();
        g.last_activity = Instant::now();
        let auto_backup = g.settings.auto_backup;
        let dirs = g.settings.backup_dirs(&st.backups_dir);
        let VaultState::Unlocked(s) = &mut g.state else { return Err(err("locked", "vault is locked")) };
        let sk = keychain::load(&s.account_id()).ok_or_else(|| err("secret_key_required", "secret key required"))?;
        s.change_master_password(&current, &new, &sk)?;
        for dir in &dirs {
            transfer::purge_auto_backups(dir);
            if auto_backup {
                let _ = transfer::auto_backup(s, dir, true);
            }
        }
        Ok(())
    })
    .await
    .map_err(|e| err("internal", e.to_string()))?
}

// ------------------------------------------------------------------------ vaults

#[tauri::command]
fn list_vaults(state: State<'_, AppState>) -> CmdResult<Vec<Vault>> {
    let st = state.inner().clone();
    let settings = st.lock().settings.clone();
    with_session(&st, |s| visible_vaults(s, &settings))
}

/// All vaults including those hidden by travel mode (for the settings screen).
#[tauri::command]
fn list_all_vaults(state: State<'_, AppState>) -> CmdResult<Vec<Vault>> {
    with_session(&state, |s| s.list_vaults())
}

#[tauri::command]
fn create_vault(state: State<'_, AppState>, mut data: VaultData) -> CmdResult<Vault> {
    // Groups are created through their own commands.
    data.group = None;
    with_session(&state, |s| s.create_vault(data))
}

#[tauri::command]
fn update_vault(state: State<'_, AppState>, id: Uuid, mut data: VaultData) -> CmdResult<()> {
    with_session(&state, |s| {
        // The group link (folder, role, owner, key epoch) is never taken from the UI.
        data.group = s.list_vaults()?.into_iter().find(|v| v.id == id).and_then(|v| v.data.group);
        s.update_vault(id, data)
    })
}

#[tauri::command]
fn delete_vault(state: State<'_, AppState>, id: Uuid) -> CmdResult<()> {
    with_session(&state, |s| {
        if s.list_vaults()?.len() <= 1 {
            return Err(CoreError::InvalidParams("cannot delete the last vault".into()));
        }
        s.delete_vault(id)
    })
}

// ------------------------------------------------------------------------- items

/// Redacted view of an item for lists and search: no passwords, OTP secrets,
/// notes, concealed fields or history ever reach the webview in bulk.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ItemSummary {
    id: Uuid,
    vault_id: Uuid,
    created_at: i64,
    updated_at: i64,
    title: String,
    category: Category,
    username: Option<String>,
    urls: Vec<String>,
    tags: Vec<String>,
    favorite: bool,
    archived: bool,
    has_password: bool,
    has_otp: bool,
}

impl From<&Item> for ItemSummary {
    fn from(i: &Item) -> Self {
        let d = &i.data;
        ItemSummary {
            id: i.id,
            vault_id: i.vault_id,
            created_at: i.created_at,
            updated_at: i.updated_at,
            title: d.title.clone(),
            category: d.category,
            username: d.username.clone(),
            urls: d.urls.clone(),
            tags: d.tags.clone(),
            favorite: d.favorite,
            archived: d.archived,
            has_password: d.password.as_deref().is_some_and(|p| !p.is_empty()),
            has_otp: d.otp.is_some() || d.fields.iter().any(|f| f.kind == FieldKind::Otp),
        }
    }
}

#[tauri::command]
fn list_items(state: State<'_, AppState>) -> CmdResult<Vec<ItemSummary>> {
    with_visible(&state, |s, vis| {
        Ok(s.list_items(None)?.iter().filter(|i| vis.contains(&i.vault_id)).map(ItemSummary::from).collect())
    })
}

/// Full (decrypted) item, requested only when the user opens it.
#[tauri::command]
fn get_item(state: State<'_, AppState>, id: Uuid) -> CmdResult<Item> {
    with_visible(&state, |s, vis| {
        let it = s.get_item(id)?;
        ensure_visible(vis, &it.vault_id)?;
        Ok(attachments::redacted(it))
    })
}

#[tauri::command]
fn create_item(state: State<'_, AppState>, vault_id: Uuid, mut data: ItemData) -> CmdResult<ItemSummary> {
    // Attachments and passkeys are never created from UI data.
    data.attachments.clear();
    data.passkey = None;
    with_visible(&state, |s, vis| {
        ensure_visible(vis, &vault_id)?;
        ensure_writable(s, &vault_id)?;
        Ok(ItemSummary::from(&s.create_item(vault_id, data)?))
    })
}

#[tauri::command]
fn update_item(state: State<'_, AppState>, id: Uuid, data: ItemData) -> CmdResult<ItemSummary> {
    with_visible(&state, |s, vis| {
        let vault = s.get_item(id)?.vault_id;
        ensure_visible(vis, &vault)?;
        ensure_writable(s, &vault)?;
        Ok(ItemSummary::from(&s.update_item(id, data)?))
    })
}

/// Toggles flags without the UI having to send (and therefore hold) the secrets.
#[tauri::command]
fn set_item_flags(state: State<'_, AppState>, id: Uuid, favorite: Option<bool>, archived: Option<bool>) -> CmdResult<ItemSummary> {
    with_visible(&state, |s, vis| {
        let it = s.get_item(id)?;
        ensure_visible(vis, &it.vault_id)?;
        let mut data = it.data.clone();
        if let Some(f) = favorite {
            data.favorite = f;
        }
        if let Some(a) = archived {
            data.archived = a;
        }
        Ok(ItemSummary::from(&s.update_item(id, data)?))
    })
}

#[tauri::command]
fn move_item(state: State<'_, AppState>, id: Uuid, vault_id: Uuid) -> CmdResult<ItemSummary> {
    with_visible(&state, |s, vis| {
        let from = s.get_item(id)?.vault_id;
        ensure_visible(vis, &from)?;
        ensure_visible(vis, &vault_id)?;
        ensure_writable(s, &from)?;
        ensure_writable(s, &vault_id)?;
        Ok(ItemSummary::from(&s.move_item(id, vault_id)?))
    })
}

#[tauri::command]
fn delete_item(state: State<'_, AppState>, id: Uuid) -> CmdResult<()> {
    with_visible(&state, |s, vis| {
        let vault = s.get_item(id)?.vault_id;
        ensure_visible(vis, &vault)?;
        ensure_writable(s, &vault)?;
        s.delete_item(id)
    })
}

#[tauri::command]
fn watchtower_report(state: State<'_, AppState>) -> CmdResult<watchtower::Report> {
    with_visible(&state, |s, vis| {
        let items: Vec<Item> = s.list_items(None)?.into_iter().filter(|i| vis.contains(&i.vault_id)).collect();
        Ok(watchtower::analyze(&items, now_unix()))
    })
}

// ------------------------------------------------------------------------- tools

#[tauri::command]
fn generate_password(options: GeneratorOptions) -> CmdResult<String> {
    Ok(generator::generate_password(&options)?.to_string())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TotpCode {
    code: String,
    remaining: u64,
    period: u64,
}

#[tauri::command]
fn totp_code(secret: String) -> CmdResult<TotpCode> {
    let secret = Zeroizing::new(secret);
    let t = Totp::parse(&secret)?;
    let (code, remaining) = t.now();
    Ok(TotpCode { code, remaining, period: t.period })
}

/// Copies a secret, hidden from Windows clipboard history/cloud, and clears it later.
#[tauri::command]
fn copy_secret(state: State<'_, AppState>, text: String) -> CmdResult<()> {
    let secs = {
        let mut g = state.lock();
        g.last_activity = Instant::now();
        g.settings.clipboard_clear_seconds
    };
    clipboard::copy_and_clear(text, secs).map_err(|e| err("clipboard", e))
}

#[tauri::command]
fn get_settings(state: State<'_, AppState>) -> Settings {
    state.lock().settings.clone()
}

/// While locked only the UI preferences (language, appearance) can change; security settings require an
/// unlocked vault (they are stored encrypted inside it).
#[tauri::command]
fn set_settings(app: AppHandle, state: State<'_, AppState>, settings: Settings) -> CmdResult<()> {
    let mut settings = settings.sanitized();
    let mut g = state.lock();
    // Travel Mode is turned on/off only through its own commands.
    settings.travel_mode = match &g.state {
        VaultState::Unlocked(s) => s.travel_active(),
        _ => g.settings.travel_mode,
    };
    let applied = match &g.state {
        VaultState::Unlocked(s) => {
            s.set_settings_blob(&settings.to_vault())?;
            settings
        }
        _ => Settings { language: settings.language, appearance: settings.appearance, ..g.settings.clone() },
    };
    applied.save_ui_prefs(&state.settings_path).map_err(|e| err("internal", e))?;
    apply_window_settings(&app, &applied);
    let lan_on = applied.lan_sync;
    let browser_changed = applied.browser_integration != g.settings.browser_integration;
    let browser_on = applied.browser_integration;
    let ssh_changed = applied.ssh_agent != g.settings.ssh_agent;
    let cli_changed = applied.cli_integration != g.settings.cli_integration;
    let (ssh_on, cli_on) = (applied.ssh_agent, applied.cli_integration);
    g.settings = applied;
    if ssh_changed || cli_changed {
        let app2 = app.clone();
        std::thread::spawn(move || {
            if ssh_changed {
                ssh_agent::apply(&app2, ssh_on);
            }
            if cli_changed {
                cli_server::apply(&app2, cli_on);
            }
        });
    }
    if browser_changed {
        let st = state.inner().clone();
        let app2 = app.clone();
        std::thread::spawn(move || browser::apply(&app2, &st, browser_on));
    }
    if !lan_on {
        g.lan.stop();
    } else if !g.lan.is_running() {
        start_lan_later(&app);
    }
    Ok(())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DevStatus {
    cli_running: bool,
    cli_path: Option<String>,
}

/// Developer tools: is the CLI server up, and where is the `opw` executable.
#[tauri::command]
fn dev_status(app: AppHandle) -> DevStatus {
    let exe = std::env::current_exe().ok();
    let cli = exe.as_ref().and_then(|e| e.parent()).map(|d| d.join(if cfg!(windows) { "opw.exe" } else { "opw" })).filter(|p| p.exists());
    let _ = &app;
    DevStatus { cli_running: cli_server::running(), cli_path: cli.map(|p| p.display().to_string()) }
}

/// Brings the main window to the front (second launch, browser extension asking to unlock).
pub(crate) fn show_main_window(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

fn apply_window_settings(app: &AppHandle, settings: &Settings) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.set_content_protected(settings.screen_protection);
    }
}

// --------------------------------------------------------------------------- run

/// Background guard: inactivity timeout, Windows session lock and system resume.
fn spawn_auto_lock(app: AppHandle, state: AppState) {
    std::thread::spawn(move || {
        let mut suspend = system::SuspendDetector::new();
        loop {
            std::thread::sleep(TICK);
            let resumed = suspend.resumed(TICK);
            let (unlocked, idle, on_system_lock) = {
                let g = state.lock();
                let minutes = g.settings.auto_lock_minutes;
                let idle = minutes > 0 && g.last_activity.elapsed() >= Duration::from_secs(u64::from(minutes) * 60);
                (matches!(g.state, VaultState::Unlocked(_)), idle, g.settings.lock_on_system_lock)
            };
            if unlocked && (idle || (on_system_lock && (resumed || system::is_session_locked()))) {
                lock_and_notify(&app, &state);
            }
        }
    });
}

/// Only the bundled UI may be loaded in the webview.
// ----------------------------------------------------------- LAN sync / pairing

#[tauri::command]
fn lan_status(state: State<'_, AppState>) -> lan::LanStatus {
    lan::status(&state.lock().lan)
}

#[tauri::command]
fn lan_sync_now(state: State<'_, AppState>) -> CmdResult<()> {
    with_session(&state, |_| Ok(()))?;
    lan::sync_soon(&state.lock().lan);
    Ok(())
}

/// Existing device: show a one-time code for adding a new device.
#[tauri::command]
fn pairing_start(app: AppHandle, state: State<'_, AppState>) -> CmdResult<String> {
    with_session(&state, |_| Ok(()))?;
    if !state.lock().lan.is_running() {
        lan::start(&app, &state);
    }
    lan::start_pairing(&mut state.lock().lan).ok_or_else(|| err("lan_unavailable", "local network unavailable"))
}

#[tauri::command]
fn pairing_cancel(state: State<'_, AppState>) {
    lan::cancel_pairing(&mut state.lock().lan);
}

/// New device (no vault yet): fetch the account header from the device showing `code`.
/// Returns that device's name.
#[tauri::command]
async fn pairing_join(state: State<'_, AppState>, code: String) -> CmdResult<String> {
    if !matches!(state.lock().state, VaultState::Empty) {
        return Err(err("already_exists", "a vault already exists"));
    }
    let res = tauri::async_runtime::spawn_blocking(move || lan::join(&code)).await.map_err(|e| err("internal", e.to_string()))?;
    let offer = res.map_err(pair_error)?;
    let name = offer.name.clone();
    state.lock().lan.joining = Some(offer);
    Ok(name)
}

/// New device: unlock the received account with the master password + Secret Key,
/// create the local replica and start syncing.
#[tauri::command]
async fn pairing_finish(app: AppHandle, state: State<'_, AppState>, master_password: String, secret_key: String) -> CmdResult<()> {
    let master_password = Zeroizing::new(master_password);
    let sk = SecretKey::parse(&secret_key)?;
    let offer = {
        let g = state.lock();
        if !matches!(g.state, VaultState::Empty) {
            return Err(err("already_exists", "a vault already exists"));
        }
        g.lan.joining.clone().ok_or_else(|| err("not_found", "no pairing in progress"))?
    };
    let header = offer.header;
    let path = state.vault_path.clone();
    let sk2 = sk.clone();
    let res = tauri::async_runtime::spawn_blocking(move || -> op_core::Result<Session> {
        op_core::sync::verify_header(&header, &master_password, &sk2)?;
        let mut s = VaultFile::create_replica(&path, &header)?.unlock(&master_password, &sk2)?;
        // Data arrives with the pairing; LAN sync fills any gap later.
        let _ = s.sync_apply(offer.records);
        Ok(s)
    })
    .await
    .map_err(|e| err("internal", e.to_string()))?;
    let session = res?;
    let _ = keychain::store(&session.account_id(), &sk);
    let mut g = state.lock();
    g.lan.joining = None;
    g.state = VaultState::Unlocked(session);
    g.last_activity = Instant::now();
    g.settings.lan_sync = true;
    adopt_vault_settings(&app, &mut g);
    if !g.settings.lan_sync {
        g.settings.lan_sync = true;
        if let VaultState::Unlocked(s) = &g.state {
            let _ = s.set_settings_blob(&g.settings.to_vault());
        }
        start_lan_later(&app);
    }
    Ok(())
}

/// Replaces this device's automatic backups (in every backup folder) with a fresh one.
/// Used when old backups still open with credentials that are no longer valid.
pub(crate) fn refresh_backups(g: &Inner, backups_dir: &std::path::Path) {
    let VaultState::Unlocked(s) = &g.state else { return };
    for dir in g.settings.backup_dirs(backups_dir) {
        transfer::purge_auto_backups(&dir);
        if g.settings.auto_backup {
            let _ = transfer::auto_backup(s, &dir, true);
        }
    }
}

/// Revokes every other device (e.g. a lost phone): new Secret Key, Account Key and
/// Vault Keys, all data re-encrypted. Returns the new Secret Key for the Emergency Kit.
/// Trusted devices must re-join with a pairing code and the new Secret Key.
#[tauri::command]
async fn rotate_keys(
    app: AppHandle,
    state: State<'_, AppState>,
    master_password: String,
    new_password: Option<String>,
    secret_key: Option<String>,
) -> CmdResult<String> {
    let master_password = Zeroizing::new(master_password);
    let new_password = new_password.filter(|p| !p.is_empty()).map(Zeroizing::new);
    let st = state.inner().clone();
    let display = tauri::async_runtime::spawn_blocking(move || {
        let mut g = st.lock();
        g.last_activity = Instant::now();
        let VaultState::Unlocked(s) = &mut g.state else { return Err(err("locked", "vault is locked")) };
        let stored = keychain::load(&s.account_id());
        // Only keep the new key in the keychain if the user had chosen to keep the old one.
        let remember = stored.is_some();
        let sk = match (secret_key.filter(|k| !k.trim().is_empty()), stored) {
            (Some(k), _) => SecretKey::parse(&k)?,
            (None, Some(k)) => k,
            (None, None) => return Err(err("secret_key_required", "secret key required")),
        };
        let new_sk = s.rotate_keys(&master_password, &sk, new_password.as_deref().map(|p| p.as_str()))?;
        if remember {
            let _ = keychain::store(&s.account_id(), &new_sk);
        }
        // The Windows Hello wrap holds the old Account Key.
        hello::reset(&st.data_dir, &s.account_id());
        let display = new_sk.display().to_string();
        // The LAN service still uses the old transport key: restart it.
        g.lan.stop();
        refresh_backups(&g, &st.backups_dir);
        Ok(display)
    })
    .await
    .map_err(|e| err("internal", e.to_string()))??;
    start_lan_later(&app);
    Ok(display)
}

fn pair_error(code: String) -> CmdError {
    match code.as_str() {
        "bad_code" => err("pair_bad_code", "invalid code"),
        "wrong_code" => err("pair_wrong_code", "wrong code"),
        "no_device" => err("pair_no_device", "no device found"),
        _ => err("pair_failed", code),
    }
}

/// Trusted device after the account keys were rotated elsewhere: fetch the new
/// header from the device showing `code`. Returns that device's name.
#[tauri::command]
async fn rejoin_start(state: State<'_, AppState>, code: String) -> CmdResult<String> {
    let account = with_session(&state, |s| Ok(s.account_id()))?;
    let res = tauri::async_runtime::spawn_blocking(move || lan::join(&code)).await.map_err(|e| err("internal", e.to_string()))?;
    let offer = res.map_err(pair_error)?;
    if offer.header.account_id != account {
        return Err(err("pair_other_account", "that device uses another account"));
    }
    let name = offer.name.clone();
    state.lock().lan.joining = Some(offer);
    Ok(name)
}

/// Re-join: build a fresh replica with the new keys, merge in everything from the
/// current file that the other device doesn't have yet (offline edits), then replace
/// the old file, which only opened with the revoked keys.
#[tauri::command]
async fn rejoin_finish(app: AppHandle, state: State<'_, AppState>, master_password: String, secret_key: String) -> CmdResult<usize> {
    let master_password = Zeroizing::new(master_password);
    let sk = SecretKey::parse(&secret_key)?;
    let (offer, old) = {
        let mut g = state.lock();
        let offer = g.lan.joining.clone().ok_or_else(|| err("not_found", "no pairing in progress"))?;
        if !matches!(g.state, VaultState::Unlocked(_)) {
            return Err(err("locked", "vault is locked"));
        }
        g.lan.stop();
        let VaultState::Unlocked(old) = std::mem::replace(&mut g.state, VaultState::Busy) else { unreachable!() };
        (offer, old)
    };
    let remember = keychain::load(&old.account_id()).is_some();
    let path = state.vault_path.clone();
    let sk2 = sk.clone();
    let res = tauri::async_runtime::spawn_blocking(move || rejoin(&path, offer, old, &master_password, &sk2))
        .await
        .map_err(|e| err("internal", e.to_string()))?;

    let mut g = state.lock();
    match res {
        Ok((session, merged)) => {
            if remember {
                let _ = keychain::store(&session.account_id(), &sk);
            }
            g.lan.joining = None;
            g.state = VaultState::Unlocked(session);
            g.last_activity = Instant::now();
            adopt_vault_settings(&app, &mut g);
            refresh_backups(&g, &state.backups_dir);
            if !g.settings.lan_sync {
                g.settings.lan_sync = true;
                if let VaultState::Unlocked(s) = &g.state {
                    let _ = s.set_settings_blob(&g.settings.to_vault());
                }
            }
            start_lan_later(&app);
            let _ = app.emit("vault-synced", ());
            Ok(merged)
        }
        Err((e, old)) => {
            g.state = match old {
                Some(s) => VaultState::Unlocked(*s),
                None => VaultState::open_or_empty(&state.vault_path),
            };
            start_lan_later(&app);
            Err(e)
        }
    }
}

type RejoinResult = Result<(Session, usize), (CmdError, Option<Box<Session>>)>;

fn rejoin(path: &std::path::Path, offer: lan::PairOffer, old: Session, pw: &str, sk: &SecretKey) -> RejoinResult {
    let tmp = path.with_extension("rejoin");
    let cleanup = |p: &std::path::Path| {
        for ext in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{ext}", p.display()));
        }
    };
    cleanup(&tmp);
    let build = || -> op_core::Result<usize> {
        let mut new = VaultFile::create_replica(&tmp, &offer.header)?.unlock(pw, sk)?;
        // First the rotated device's rows, so vaults keep their new keys; then only
        // what is newer on this device is merged on top.
        new.sync_apply(offer.records)?;
        let merged = new.merge_from(&old)?;
        // Device-local settings (auto-lock, clipboard…) carry over.
        if let Some(blob) = old.settings_blob()? {
            new.set_settings_blob(&blob)?;
        }
        drop(new.lock());
        Ok(merged)
    };
    let merged = match build() {
        Ok(n) => n,
        Err(e) => {
            cleanup(&tmp);
            return Err((e.into(), Some(Box::new(old))));
        }
    };
    // Close the old file, then swap the files; the old one is removed only once the
    // new one is in place.
    drop(old.lock());
    let revoked = path.with_extension("revoked");
    cleanup(&revoked);
    if let Err(e) = std::fs::rename(path, &revoked) {
        cleanup(&tmp);
        return Err((err("internal", e.to_string()), None));
    }
    if let Err(e) = std::fs::rename(&tmp, path) {
        let _ = std::fs::rename(&revoked, path);
        return Err((err("internal", e.to_string()), None));
    }
    cleanup(&revoked);
    for ext in ["-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{ext}", path.display()));
    }
    match VaultFile::open(path).and_then(|f| f.unlock(pw, sk)) {
        Ok(s) => Ok((s, merged)),
        Err(e) => Err((e.into(), None)),
    }
}

fn is_allowed_url(url: &tauri::Url) -> bool {
    match url.scheme() {
        "tauri" => true,
        "http" | "https" => {
            let host = url.host_str().unwrap_or("");
            host == "tauri.localhost" || (cfg!(debug_assertions) && host == "localhost" && url.port() == Some(1420))
        }
        _ => false,
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        // Must be first: a second launch focuses the running window instead of
        // opening the same vault file twice.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| show_main_window(app)))
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            // Local (non-roaming) app data: in a domain, Roaming AppData is copied
            // to file servers and other machines.
            let dir = app.path().app_local_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let vault_path = dir.join(VAULT_FILE);
            let settings_path = dir.join("settings.json");
            let backups_dir = dir.join("backups");
            let settings = Settings::load_prelock(&settings_path);
            let initial = if vault_path.exists() { VaultState::Locked(VaultFile::open(&vault_path)?) } else { VaultState::Empty };

            let window = WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
                .title("OpenPassword")
                .inner_size(1200.0, 760.0)
                .min_inner_size(900.0, 560.0)
                .center()
                // Custom, macOS-style title bar drawn by the UI (traffic-light buttons);
                // Windows 11 still provides the shadow, rounded corners and resize borders.
                .decorations(false)
                .shadow(true)
                // Nothing typed in the app (usernames, URLs, notes) is kept in the
                // WebView2 profile: no form autofill database, caches or storage on disk.
                .incognito(true)
                .on_navigation(is_allowed_url)
                .on_new_window(|_, _| NewWindowResponse::Deny)
                .build()?;
            system::harden_webview(&window);

            let state = AppState {
                inner: Arc::new(Mutex::new(Inner {
                    state: initial,
                    last_activity: Instant::now(),
                    settings,
                    failed_unlocks: 0,
                    retry_after: None,
                    pending_import: None,
                    pending_onepassword: None,
                    lan: lan::Lan::default(),
                    pending_export_file: None,
                })),
                vault_path,
                data_dir: dir.clone(),
                browser: Arc::default(),
                backups_dir,
                settings_path,
            };
            spawn_auto_lock(app.handle().clone(), state.clone());
            sharing::spawn_sync(app.handle().clone());
            if state.lock().settings.browser_integration {
                browser::apply(app.handle(), &state, true);
            }
            let (ssh_on, cli_on) = { let g = state.lock(); (g.settings.ssh_agent, g.settings.cli_integration) };
            let handle = app.handle().clone();
            // After `manage`: the pipe handlers look the state up through the app handle.
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(300));
                ssh_agent::apply(&handle, ssh_on);
                cli_server::apply(&handle, cli_on);
            });
            app.manage(state);
            Ok(())
        })
        .on_window_event(|window, event| {
            let Some(state) = window.try_state::<AppState>() else { return };
            match event {
                tauri::WindowEvent::Destroyed => {
                    lock_now(&mut state.lock());
                }
                tauri::WindowEvent::Resized(_) if window.is_minimized().unwrap_or(false) => {
                    let locked = {
                        let mut g = state.lock();
                        g.settings.lock_on_minimize && lock_now(&mut g)
                    };
                    if locked {
                        let _ = window.emit("vault-locked", ());
                    }
                }
                _ => {}
            }
        })
        .invoke_handler(tauri::generate_handler![
            status,
            acknowledge_integrity,
            create_account,
            unlock,
            lock,
            activity,
            forget_secret_key,
            reveal_secret_key,
            change_master_password,
            list_vaults,
            list_all_vaults,
            create_vault,
            update_vault,
            delete_vault,
            list_items,
            get_item,
            create_item,
            update_item,
            set_item_flags,
            move_item,
            delete_item,
            watchtower_report,
            breach::watchtower_scan,
            breach::watchtower_cached,
            account::account_info,
            account::copy_secret_key,
            account::setup_code,
            account::recovery_create,
            account::recovery_remove,
            account::recovery_available,
            account::recover_account,
            tools::passencrypt,
            travel::travel_status,
            travel::travel_enable,
            travel::travel_disable,
            access::dev_access_respond,
            sharing::sharing_me,
            sharing::contacts_list,
            sharing::contact_preview,
            sharing::contact_add,
            sharing::contact_remove,
            sharing::share_items,
            sharing::share_pick,
            sharing::share_open_code,
            sharing::share_import,
            sharing::groups_list,
            sharing::group_create,
            sharing::group_set_member,
            sharing::group_remove_member,
            sharing::group_inspect,
            sharing::group_join,
            sharing::group_leave,
            sharing::group_sync_now,
            ssh_agent::ssh_status,
            ssh_agent::ssh_generate_key,
            dev_status,
            hello::hello_status,
            hello::hello_enable,
            hello::hello_disable,
            hello::unlock_hello,
            browser::browser_status,
            browser::browser_pair_respond,
            browser::browser_revoke,
            browser::browser_open_extension_dir,
            attachments::attachment_add,
            attachments::attachment_save,
            attachments::attachment_remove,
            generate_password,
            totp_code,
            copy_secret,
            get_settings,
            set_settings,
            transfer::import_pick,
            transfer::import_commit,
            transfer::import_cancel,
            transfer::onepassword_sign_in,
            transfer::onepassword_totp,
            transfer::onepassword_cancel,
            icons::site_icon,
            lan_status,
            lan_sync_now,
            pairing_start,
            pairing_cancel,
            pairing_join,
            pairing_finish,
            rotate_keys,
            rejoin_start,
            rejoin_finish,
            transfer::pick_backup_mirror,
            transfer::export_encrypted,
            transfer::import_export_password,
            transfer::export_csv,
            transfer::backup_now,
            transfer::restore_backup,
            transfer::backups_info,
        ])
        .build(tauri::generate_context!())
        .expect("error while building OpenPassword");

    app.run(|handle, event| {
        if let RunEvent::Exit = event {
            if let Some(state) = handle.try_state::<AppState>() {
                lock_now(&mut state.lock());
                let _ = std::fs::remove_file(state.data_dir.join(browser::ENDPOINT_FILE));
            }
            // Don't leave a copied password behind when the app closes.
            clipboard::clear_if_ours(None);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use op_core::model::ItemData;

    const PW: &str = "correct horse battery staple";

    #[test]
    fn rejoin_swaps_the_file_and_keeps_offline_edits() {
        let dir = tempfile::tempdir().unwrap();
        let (mut a, sk) = VaultFile::create(dir.path().join("a.opvault"), PW, KdfParams::MINIMUM).unwrap();
        let path = dir.path().join(VAULT_FILE);
        let mut b = VaultFile::create_replica(&path, &a.account_header().unwrap()).unwrap().unlock(PW, &sk).unwrap();
        let vault = a.list_vaults().unwrap()[0].id;
        b.sync_apply(a.sync_changes_for(&[]).unwrap()).unwrap();
        let mut d = ItemData::default();
        d.title = "Offline on B".into();
        b.create_item(vault, d).unwrap();
        b.set_settings_blob(b"local-settings").unwrap();

        let new_sk = a.rotate_keys(PW, &sk, None).unwrap();
        let offer = || lan::PairOffer { header: a.account_header().unwrap(), name: "A".into(), records: a.sync_changes_for(&[]).unwrap() };

        // Wrong Secret Key: the old session comes back untouched.
        let Err((_, Some(b))) = rejoin(&path, offer(), b, PW, &sk) else { panic!("must fail and return the session") };
        assert_eq!(b.list_items(None).unwrap().len(), 1);
        assert!(!path.with_extension("rejoin").exists());

        let (s, merged) = rejoin(&path, offer(), *b, PW, &new_sk).map_err(|(e, _)| e.message).unwrap();
        assert_eq!(merged, 1);
        assert_eq!(s.list_items(None).unwrap()[0].data.title, "Offline on B");
        assert_eq!(s.settings_blob().unwrap().unwrap().as_slice(), b"local-settings");
        drop(s.lock());
        for leftover in ["rejoin", "revoked"] {
            assert!(!path.with_extension(leftover).exists(), "{leftover} file left behind");
        }
        assert!(VaultFile::open(&path).unwrap().unlock(PW, &sk).is_err());
        assert!(VaultFile::open(&path).unwrap().unlock(PW, &new_sk).is_ok());
    }
}
