//! Import, export, backup and restore.
//!
//! File dialogs are opened from Rust (the webview has no filesystem or dialog
//! permission). The AppState mutex is never held while a dialog is open, so
//! auto-lock keeps working.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use op_core::import::{self, ImportReport};
use op_core::{Error as CoreError, Session, VaultFile, export, now_unix, secure_export};
use serde::Serialize;
use tauri::{AppHandle, Emitter, State};
use tauri_plugin_dialog::DialogExt;
use uuid::Uuid;

use crate::{AppState, CmdResult, VaultState, err, keychain, visible_vaults, with_session};

const MAX_AUTO_BACKUPS: usize = 10;
const AUTO_BACKUP_INTERVAL_SECS: i64 = 24 * 3600;

pub(crate) struct PendingImport {
    report: ImportReport,
    /// The plaintext export file, if the import came from one (offered for shredding).
    source: Option<PathBuf>,
}

fn pick_path(app: &AppHandle, title: &str, filters: &[(&str, &[&str])]) -> Option<PathBuf> {
    let mut d = app.dialog().file().set_title(title);
    for (name, exts) in filters {
        d = d.add_filter(*name, exts);
    }
    d.blocking_pick_file()?.into_path().ok()
}

fn save_path(app: &AppHandle, title: &str, default_name: &str, filter: (&str, &[&str])) -> Option<PathBuf> {
    app.dialog()
        .file()
        .set_title(title)
        .set_file_name(default_name)
        .add_filter(filter.0, filter.1)
        .blocking_save_file()?
        .into_path()
        .ok()
}

async fn blocking<T: Send + 'static>(f: impl FnOnce() -> CmdResult<T> + Send + 'static) -> CmdResult<T> {
    tauri::async_runtime::spawn_blocking(f).await.map_err(|e| err("internal", e.to_string()))?
}

// ------------------------------------------------------------------------ import

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ImportPreview {
    file_name: String,
    format: String,
    total: usize,
    duplicates: usize,
    skipped: usize,
    warnings: Vec<String>,
    folders: Vec<String>,
    sample: Vec<String>,
}

/// Opens a file picker, parses the file and keeps it pending for confirmation.
/// Returns `None` if the user cancelled the dialog.
#[tauri::command]
pub(crate) async fn import_pick(app: AppHandle, state: State<'_, AppState>) -> CmdResult<Option<ImportPreview>> {
    with_session(&state, |_| Ok(()))?; // must be unlocked
    let st = state.inner().clone();
    blocking(move || {
        let Some(path) = pick_path(
            &app,
            "Import",
            &[
                ("OpenPassword / 1Password / CSV / JSON", &["opexport", "1pux", "csv", "json", "txt"]),
                ("OpenPassword (.opexport)", &["opexport"]),
                ("1Password (.1pux)", &["1pux"]),
            ],
        ) else {
            return Ok(None);
        };
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        if let Some(kind) = encrypted_export_kind(&path)? {
            return match kind {
                // Same account: opens with the unlocked session, nothing to type.
                secure_export::ExportKind::Account(_) => {
                    let bytes = read_export(&path)?;
                    let report = with_session(&st, |s| secure_export::open_export(&bytes, secure_export::Protection::Account(s)))
                        .map_err(|e| if e.code == "invalid_credentials" { err("export_other_account", "export belongs to another account") } else { e })?;
                    // An encrypted file is not offered for shredding.
                    stage_import(&st, report, name, None).map(Some)
                }
                secure_export::ExportKind::Password => {
                    st.lock().pending_export_file = Some(path);
                    Err(err("export_password_required", name))
                }
            };
        }
        let report = read_import(&path)?;
        stage_import(&st, report, name, Some(path)).map(Some)
    })
    .await
}

fn encrypted_export_kind(path: &Path) -> CmdResult<Option<secure_export::ExportKind>> {
    use std::io::Read;
    let mut head = vec![0u8; 128];
    let n = std::fs::File::open(path).and_then(|mut f| f.read(&mut head)).map_err(|e| err("io", e.to_string()))?;
    head.truncate(n);
    if !secure_export::is_encrypted_export(&head) {
        return Ok(None);
    }
    Ok(Some(secure_export::export_kind(&head)?))
}

fn read_export(path: &Path) -> CmdResult<Vec<u8>> {
    let size = std::fs::metadata(path).map_err(|e| err("io", e.to_string()))?.len();
    if size > secure_export::MAX_EXPORT_BYTES as u64 {
        return Err(err("invalid_params", "file is too large"));
    }
    std::fs::read(path).map_err(|e| err("io", e.to_string()))
}

/// Opens the password-protected export chosen in `import_pick`. On a wrong password
/// the file stays pending so the user can retry.
#[tauri::command]
pub(crate) async fn import_export_password(state: State<'_, AppState>, password: String) -> CmdResult<ImportPreview> {
    with_session(&state, |_| Ok(()))?;
    let password = zeroize::Zeroizing::new(password);
    let st = state.inner().clone();
    blocking(move || {
        let path = st.lock().pending_export_file.clone().ok_or_else(|| err("not_found", "no export pending"))?;
        let bytes = read_export(&path)?;
        let report = secure_export::open_export(&bytes, secure_export::Protection::Password(&password))?;
        st.lock().pending_export_file = None;
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        stage_import(&st, report, name, None)
    })
    .await
}

/// Computes the preview (duplicates against the vault, folders, sample titles) and
/// keeps the parsed report pending until the user confirms or cancels.
fn stage_import(st: &AppState, report: ImportReport, file_name: String, source: Option<PathBuf>) -> CmdResult<ImportPreview> {
    let existing = with_session(st, |s| s.list_items(None))?;
    let mut seen: HashSet<String> = existing.iter().map(|i| import::dedupe_key(&i.data)).collect();
    let duplicates = report.items.iter().filter(|i| !seen.insert(import::dedupe_key(&i.data))).count();

    let mut folders: Vec<String> = report.items.iter().filter_map(|i| i.folder.clone()).collect();
    folders.sort();
    folders.dedup();
    let preview = ImportPreview {
        file_name,
        format: report.format.clone(),
        total: report.items.len(),
        duplicates,
        skipped: report.skipped,
        warnings: report.warnings.iter().take(20).cloned().collect(),
        folders,
        sample: report.items.iter().take(8).map(|i| i.data.title.clone()).collect(),
    };
    let mut g = st.lock();
    if !matches!(g.state, VaultState::Unlocked(_)) {
        return Err(err("locked", "vault is locked"));
    }
    g.pending_import = Some(PendingImport { report, source });
    Ok(preview)
}

// ------------------------------------------------------ direct import from 1Password

/// Result of a 1Password sign-in step.
#[derive(Serialize)]
#[serde(tag = "status", rename_all = "camelCase")]
pub(crate) enum OnePasswordStep {
    /// The account has two-step verification: call `onepassword_totp`.
    NeedTotp,
    Preview { preview: ImportPreview },
}

fn op_err(e: op_1password::Error) -> crate::CmdError {
    use op_1password::Error as E;
    let code = match &e {
        E::InvalidCredentials => "op_invalid_credentials",
        E::InvalidSecretKey => "op_invalid_secret_key",
        E::InvalidSignInAddress => "op_invalid_address",
        E::InvalidTotp => "op_invalid_totp",
        E::PasswordLoginUnavailable => "op_sso_unsupported",
        E::Network(_) => "op_network",
        _ => "op_error",
    };
    err(code, e.to_string())
}

/// Progress of a direct 1Password import, for the progress bar (no secrets).
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct OnePasswordProgress {
    /// "signin" | "keys" | "vaults" | "preparing"
    stage: &'static str,
    done: usize,
    total: usize,
    items: usize,
}

fn op_progress(app: &AppHandle, stage: &'static str, done: usize, total: usize, items: usize) {
    let _ = app.emit("onepassword-progress", OnePasswordProgress { stage, done, total, items });
}

/// Downloads every readable vault, signs out and stages the import.
fn finish_onepassword(app: &AppHandle, st: &AppState, mut session: op_1password::Session, email: &str) -> CmdResult<OnePasswordStep> {
    let vaults = session.download_with_progress(|p| match p {
        op_1password::Progress::Keys => op_progress(app, "keys", 0, 0, 0),
        op_1password::Progress::Vault { done, total, items } => op_progress(app, "vaults", done, total, items),
    });
    session.sign_out();
    op_progress(app, "preparing", 0, 0, 0);
    let vaults: Vec<import::OnlineVault> = vaults
        .map_err(op_err)?
        .into_iter()
        .map(|v| import::OnlineVault {
            name: v.name,
            undecryptable: v.undecryptable,
            items: v
                .items
                .into_iter()
                .map(|i| import::OnlineItem {
                    template_uuid: i.template_uuid,
                    created_at: i.created_at,
                    updated_at: i.updated_at,
                    overview: i.overview,
                    details: i.details,
                })
                .collect(),
        })
        .collect();
    let report = import::report_from_online(&vaults);
    drop(vaults);
    let preview = stage_import(st, report, email.to_string(), None)?;
    Ok(OnePasswordStep::Preview { preview })
}

/// Signs in to 1Password.com with email + Secret Key + password. Nothing is stored:
/// the credentials live only for this call (and the pending 2FA step).
#[tauri::command]
pub(crate) async fn onepassword_sign_in(
    app: AppHandle,
    state: State<'_, AppState>,
    email: String,
    sign_in_address: String,
    secret_key: String,
    password: String,
) -> CmdResult<OnePasswordStep> {
    with_session(&state, |_| Ok(()))?; // must be unlocked
    let st = state.inner().clone();
    let password = zeroize::Zeroizing::new(password);
    let secret_key = zeroize::Zeroizing::new(secret_key);
    blocking(move || {
        let email = email.trim().to_string();
        let creds = op_1password::Credentials { email: email.clone(), password, secret_key, sign_in_address };
        op_progress(&app, "signin", 0, 0, 0);
        match op_1password::sign_in(creds, env!("CARGO_PKG_VERSION")).map_err(op_err)? {
            op_1password::Login::Done(session) => finish_onepassword(&app, &st, session, &email),
            op_1password::Login::NeedTotp(pending) => {
                let mut g = st.lock();
                if !matches!(g.state, VaultState::Unlocked(_)) {
                    return Err(err("locked", "vault is locked"));
                }
                g.pending_onepassword = Some((pending, email));
                Ok(OnePasswordStep::NeedTotp)
            }
        }
    })
    .await
}

#[tauri::command]
pub(crate) async fn onepassword_totp(app: AppHandle, state: State<'_, AppState>, code: String) -> CmdResult<OnePasswordStep> {
    with_session(&state, |_| Ok(()))?;
    let st = state.inner().clone();
    blocking(move || {
        let (pending, email) = st.lock().pending_onepassword.take().ok_or_else(|| err("not_found", "no 1Password sign-in in progress"))?;
        match pending.submit(&code) {
            Ok(session) => finish_onepassword(&app, &st, session, &email),
            Err((e, retry)) => {
                if let Some(p) = retry {
                    st.lock().pending_onepassword = Some((*p, email));
                }
                Err(op_err(e))
            }
        }
    })
    .await
}

#[tauri::command]
pub(crate) fn onepassword_cancel(state: State<'_, AppState>) {
    state.lock().pending_onepassword = None;
}

/// Parses an import file. `.1pux` archives are streamed from disk (they can be
/// large because of attachments, and only `export.data` is inflated); everything
/// else is size-checked and read into a zeroizing buffer.
pub(crate) fn read_import(path: &Path) -> CmdResult<ImportReport> {
    use std::io::Read;
    let io = |e: std::io::Error| err("io", e.to_string());
    let mut file = std::fs::File::open(path).map_err(io)?;
    let mut magic = [0u8; 4];
    let n = file.read(&mut magic).map_err(io)?;
    if n == 4 && &magic == b"PK\x03\x04" {
        return Ok(import::parse_1pux(std::io::BufReader::new(std::fs::File::open(path).map_err(io)?))?);
    }
    let size = file.metadata().map_err(io)?.len();
    if size > import::MAX_IMPORT_BYTES as u64 {
        return Err(err("invalid_params", "file is too large"));
    }
    let bytes = zeroize::Zeroizing::new(std::fs::read(path).map_err(io)?);
    Ok(import::parse(&bytes)?)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ImportResult {
    imported: usize,
    duplicates_skipped: usize,
    vaults_created: usize,
    attachments_added: usize,
    source_deleted: bool,
}

/// Runs on a worker thread so large imports don't freeze the window.
#[tauri::command]
pub(crate) async fn import_commit(
    state: State<'_, AppState>,
    target_vault: Uuid,
    folders_as_vaults: bool,
    skip_duplicates: bool,
    delete_source: bool,
) -> CmdResult<ImportResult> {
    let st = state.inner().clone();
    blocking(move || {
        let pending = st.lock().pending_import.take().ok_or_else(|| err("not_found", "nothing to import"))?;
        let mut result = with_session(&st, |s| commit(s, pending.report, target_vault, folders_as_vaults, skip_duplicates))?;
        if delete_source && let Some(src) = &pending.source {
            result.source_deleted = wipe_file(src);
        }
        Ok(result)
    })
    .await
}

/// Overwrites a plaintext export with zeros before deleting it. On SSDs and
/// copy-on-write file systems the old blocks may survive (the UI says so), but this
/// defeats casual recovery tools and leaves no readable file behind.
fn wipe_file(path: &Path) -> bool {
    use std::io::{Seek, Write};
    if let Ok(len) = std::fs::metadata(path).map(|m| m.len())
        && let Ok(mut f) = std::fs::OpenOptions::new().write(true).open(path)
    {
        let zeros = vec![0u8; 64 * 1024];
        let mut left = len;
        let _ = f.rewind();
        while left > 0 {
            let n = left.min(zeros.len() as u64) as usize;
            if f.write_all(&zeros[..n]).is_err() {
                break;
            }
            left -= n as u64;
        }
        let _ = f.sync_all();
    }
    std::fs::remove_file(path).is_ok()
}

fn commit(
    s: &mut Session,
    report: ImportReport,
    target: Uuid,
    folders_as_vaults: bool,
    skip_duplicates: bool,
) -> op_core::Result<ImportResult> {
    let vaults = s.list_vaults()?;
    if !vaults.iter().any(|v| v.id == target) {
        return Err(CoreError::NotFound("target vault".into()));
    }
    let mut by_name: HashMap<String, Uuid> = vaults.iter().map(|v| (v.data.name.to_lowercase(), v.id)).collect();
    // Existing items by dedupe key: a duplicate that brings files or a passkey the
    // existing item lacks (e.g. a .1pux after a direct import) completes that item.
    let existing: HashMap<String, Uuid> =
        if skip_duplicates { s.list_items(None)?.iter().map(|i| (import::dedupe_key(&i.data), i.id)).collect() } else { HashMap::new() };
    let mut seen: HashSet<String> = existing.keys().cloned().collect();

    let mut res = ImportResult { imported: 0, duplicates_skipped: 0, vaults_created: 0, attachments_added: 0, source_deleted: false };
    let mut batch = Vec::with_capacity(report.items.len());
    for mut item in report.items {
        let key = import::dedupe_key(&item.data);
        if skip_duplicates && !seen.insert(key.clone()) {
            res.duplicates_skipped += 1;
            if let Some(id) = existing.get(&key)
                && (!item.files.is_empty() || item.data.passkey.is_some())
            {
                res.attachments_added += s.merge_into_item(*id, &item.files, item.data.passkey.take())?;
            }
            continue;
        }
        res.attachments_added += item.files.len();
        let files = std::mem::take(&mut item.files);
        let mut data = item.data;
        let vault_id = match item.folder {
            Some(folder) if folders_as_vaults => match by_name.get(&folder.to_lowercase()) {
                Some(id) => *id,
                None => {
                    let v = s.create_vault(op_core::model::VaultData { name: folder.clone(), ..Default::default() })?;
                    by_name.insert(folder.to_lowercase(), v.id);
                    res.vaults_created += 1;
                    v.id
                }
            },
            Some(folder) => {
                if !data.tags.iter().any(|t| t.eq_ignore_ascii_case(&folder)) {
                    data.tags.push(folder);
                }
                target
            }
            None => target,
        };
        batch.push((vault_id, data, files));
    }
    // One transaction: a failure leaves the vault exactly as it was.
    res.imported = s.create_items_with_files(batch)?;
    Ok(res)
}

#[tauri::command]
pub(crate) fn import_cancel(state: State<'_, AppState>) {
    state.lock().pending_import = None;
}

// ------------------------------------------------------------------------ export

/// Writes an UNENCRYPTED CSV after re-checking the master password.
#[tauri::command]
pub(crate) async fn export_csv(app: AppHandle, state: State<'_, AppState>, master_password: String) -> CmdResult<bool> {
    let st = state.inner().clone();
    blocking(move || {
        // Verify first so a wrong password never opens a dialog.
        with_session(&st, |s| {
            let sk = keychain::load(&s.account_id()).ok_or(CoreError::InvalidSecretKey)?;
            s.verify_credentials(&master_password, &sk)
        })?;
        let Some(path) = save_path(&app, "Export", "openpassword-export.csv", ("CSV", &["csv"])) else {
            return Ok(false);
        };
        let settings = st.lock().settings.clone();
        let csv = with_session(&st, |s| {
            // Travel mode applies to exports too: hidden vaults are never written out.
            let names: HashMap<Uuid, String> = visible_vaults(s, &settings)?.into_iter().map(|v| (v.id, v.data.name)).collect();
            let items = s.list_items(None)?;
            export::to_csv(items.iter().filter_map(|i| names.get(&i.vault_id).map(|n| (n.as_str(), &i.data))))
        })?;
        std::fs::write(&path, &*csv).map_err(|e| err("io", e.to_string()))?;
        Ok(true)
    })
    .await
}

/// Writes an ENCRYPTED export (`.opexport`) after re-checking the master password.
/// `mode` is "password" (portable, needs `export_password`) or "account" (only this
/// account can open it).
#[tauri::command]
pub(crate) async fn export_encrypted(
    app: AppHandle,
    state: State<'_, AppState>,
    master_password: String,
    mode: String,
    export_password: Option<String>,
) -> CmdResult<bool> {
    let master_password = zeroize::Zeroizing::new(master_password);
    let export_password = export_password.map(zeroize::Zeroizing::new);
    let st = state.inner().clone();
    blocking(move || {
        if mode == "password" {
            secure_export::check_export_password(export_password.as_deref().map_or("", |s| s.as_str()))
                .map_err(|_| err("export_password_weak", "export password is too weak"))?;
        } else if mode != "account" {
            return Err(err("invalid_params", "unknown export mode"));
        }
        with_session(&st, |s| {
            let sk = keychain::load(&s.account_id()).ok_or(CoreError::InvalidSecretKey)?;
            s.verify_credentials(&master_password, &sk)
        })?;
        let date = chrono_date();
        let Some(path) = save_path(&app, "Export", &format!("openpassword-{date}.opexport"), ("OpenPassword export", &["opexport"])) else {
            return Ok(false);
        };
        let settings = st.lock().settings.clone();
        let file = with_session(&st, |s| {
            // Travel mode applies to exports too: hidden vaults are never written out.
            let vaults = visible_vaults(s, &settings)?;
            let items = s.list_items(None)?;
            let groups: Vec<(String, Vec<op_core::model::ItemData>)> = vaults
                .iter()
                .map(|v| (v.data.name.clone(), items.iter().filter(|i| i.vault_id == v.id).map(|i| i.data.clone()).collect()))
                .collect();
            // Attachment contents of the exported items.
            let mut files = Vec::new();
            for it in items.iter().filter(|i| vaults.iter().any(|v| v.id == i.vault_id)) {
                for a in &it.data.attachments {
                    if let Ok((_, bytes)) = s.attachment(it.id, a.id) {
                        files.push((a.id, bytes));
                    }
                }
            }
            let refs = groups.iter().map(|(n, i)| (n.as_str(), i.clone()));
            match &export_password {
                Some(pw) if mode == "password" => secure_export::seal_export(refs, files, secure_export::Protection::Password(pw)),
                _ => secure_export::seal_export(refs, files, secure_export::Protection::Account(s)),
            }
        })?;
        write_atomic(&path, &file).map_err(|e| err("io", e.to_string()))?;
        Ok(true)
    })
    .await
}

/// Writes next to the destination and renames, so a crash never leaves a truncated
/// export that looks valid.
pub(crate) fn write_atomic(path: &Path, data: &[u8]) -> std::io::Result<()> {
    let tmp = path.with_extension("opexport.tmp");
    std::fs::write(&tmp, data)?;
    std::fs::rename(&tmp, path).inspect_err(|_| {
        let _ = std::fs::remove_file(&tmp);
    })
}

fn chrono_date() -> String {
    // YYYY-MM-DD from Unix time (civil-from-days, no extra dependency).
    let days = now_unix().div_euclid(86_400);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

// ------------------------------------------------------------------------ backup

fn backup_name(prefix: &str) -> String {
    format!("{prefix}-{}.opvault", now_unix())
}

fn list_auto_backups(dir: &Path) -> Vec<(i64, PathBuf)> {
    let mut v: Vec<(i64, PathBuf)> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            let ts = name.strip_prefix("auto-")?.strip_suffix(".opvault")?.parse().ok()?;
            Some((ts, e.path()))
        })
        .collect();
    v.sort_by_key(|(ts, _)| std::cmp::Reverse(*ts));
    v
}

/// Takes a snapshot if the newest automatic backup is older than a day (or `force`);
/// prunes old ones.
pub(crate) fn auto_backup(session: &Session, dir: &Path, force: bool) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let existing = list_auto_backups(dir);
    if !force && existing.first().is_some_and(|(ts, _)| now_unix() - ts < AUTO_BACKUP_INTERVAL_SECS) {
        return Ok(());
    }
    session.backup_to(dir.join(backup_name("auto"))).map_err(|e| e.to_string())?;
    for (_, old) in list_auto_backups(dir).into_iter().skip(MAX_AUTO_BACKUPS) {
        let _ = std::fs::remove_file(old);
    }
    Ok(())
}

/// Deletes automatic backups. Called after a master-password change: those files are
/// wrapped with the OLD password, so if it leaked they would still open the vault.
pub(crate) fn purge_auto_backups(dir: &Path) {
    for (_, p) in list_auto_backups(dir) {
        let _ = std::fs::remove_file(p);
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BackupsInfo {
    dir: String,
    count: usize,
    latest: Option<i64>,
}

#[tauri::command]
pub(crate) fn backups_info(state: State<'_, AppState>) -> BackupsInfo {
    let list = list_auto_backups(&state.backups_dir);
    BackupsInfo { dir: state.backups_dir.display().to_string(), count: list.len(), latest: list.first().map(|(ts, _)| *ts) }
}

/// Lets the user choose the extra backup folder; writes a first backup there right
/// away so a wrong choice (read-only drive…) shows up immediately.
#[tauri::command]
pub(crate) async fn pick_backup_mirror(app: AppHandle, state: State<'_, AppState>) -> CmdResult<Option<String>> {
    with_session(&state, |_| Ok(()))?;
    let st = state.inner().clone();
    blocking(move || {
        let Some(dir) = app.dialog().file().set_title("Backup folder").blocking_pick_folder().and_then(|p| p.into_path().ok()) else {
            return Ok(None);
        };
        let dest = dir.join("OpenPassword backups");
        let g = st.lock();
        let VaultState::Unlocked(s) = &g.state else { return Err(err("locked", "vault is locked")) };
        auto_backup(s, &dest, true).map_err(|e| err("backup_failed", e))?;
        Ok(Some(dir.display().to_string()))
    })
    .await
}

/// Saves an encrypted copy of the vault wherever the user chooses.
#[tauri::command]
pub(crate) async fn backup_now(app: AppHandle, state: State<'_, AppState>) -> CmdResult<bool> {
    with_session(&state, |_| Ok(()))?;
    let st = state.inner().clone();
    blocking(move || {
        let Some(path) = save_path(&app, "Backup", &backup_name("openpassword-backup"), ("OpenPassword vault", &["opvault"]))
        else {
            return Ok(false);
        };
        if path.exists() {
            // The save dialog already asked the user to confirm overwriting.
            std::fs::remove_file(&path).map_err(|e| err("io", e.to_string()))?;
        }
        with_session(&st, |s| s.backup_to(&path))?;
        Ok(true)
    })
    .await
}

/// Replaces the local vault with a backup (or a vault copied from another computer).
/// Only allowed while locked or before setup; the current file is kept in the
/// backups folder, never deleted.
#[tauri::command]
pub(crate) async fn restore_backup(app: AppHandle, state: State<'_, AppState>) -> CmdResult<bool> {
    if matches!(state.lock().state, VaultState::Unlocked(_) | VaultState::Busy) {
        return Err(err("not_locked", "lock the vault before restoring"));
    }
    let st = state.inner().clone();
    blocking(move || {
        let Some(src) = pick_path(&app, "Restore", &[("OpenPassword vault", &["opvault"])]) else {
            return Ok(false);
        };
        if src == st.vault_path {
            return Err(err("invalid_params", "that is the current vault"));
        }
        // Validate a private copy (opening a SQLite file may write to it, and the
        // user's backup must stay untouched). Rejects foreign/crafted files: wrong
        // format, downgraded KDF header, unexpected schema objects.
        let staged = st.vault_path.with_extension("opvault-restore");
        let _ = std::fs::remove_file(&staged);
        std::fs::copy(&src, &staged).map_err(|e| err("io", e.to_string()))?;
        if let Err(e) = VaultFile::open(&staged) {
            let _ = std::fs::remove_file(&staged);
            for ext in ["opvault-restore-wal", "opvault-restore-shm"] {
                let _ = std::fs::remove_file(staged.with_extension(ext));
            }
            return Err(e.into());
        }
        for ext in ["opvault-restore-wal", "opvault-restore-shm"] {
            let _ = std::fs::remove_file(staged.with_extension(ext));
        }

        let mut g = st.lock();
        if matches!(g.state, VaultState::Unlocked(_) | VaultState::Busy) {
            return Err(err("not_locked", "lock the vault before restoring"));
        }
        g.state = VaultState::Busy; // closes the current connection
        let outcome = (|| -> CmdResult<()> {
            if st.vault_path.exists() {
                std::fs::create_dir_all(&st.backups_dir).map_err(|e| err("io", e.to_string()))?;
                let keep = st.backups_dir.join(backup_name("replaced"));
                std::fs::rename(&st.vault_path, &keep).map_err(|e| err("io", e.to_string()))?;
                for ext in ["opvault-wal", "opvault-shm"] {
                    let _ = std::fs::remove_file(st.vault_path.with_extension(ext));
                }
            }
            std::fs::rename(&staged, &st.vault_path).map_err(|e| err("io", e.to_string()))?;
            Ok(())
        })();
        g.state = match VaultFile::open(&st.vault_path) {
            Ok(f) => VaultState::Locked(f),
            Err(_) => VaultState::Empty,
        };
        outcome.map(|_| true)
    })
    .await
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use op_core::crypto::KdfParams;
    use op_core::{SecretKey, VaultFile};

    use super::*;

    const PW: &str = "correct horse battery staple";

    fn write_1pux(path: &Path, items_personal: &str, items_work: &str) {
        let data = format!(
            r#"{{"accounts":[{{"attrs":{{"accountName":"Ana"}},"vaults":[
                {{"attrs":{{"name":"Personal"}},"items":[{items_personal}]}},
                {{"attrs":{{"name":"Trabajo"}},"items":[{items_work}]}}]}}]}}"#
        );
        let mut w = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
        let opts = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        w.start_file("export.attributes", opts).unwrap();
        w.write_all(br#"{"version":3}"#).unwrap();
        w.start_file("export.data", opts).unwrap();
        w.write_all(data.as_bytes()).unwrap();
        w.finish().unwrap();
    }

    fn login(title: &str, user: &str, pw: &str, url: &str) -> String {
        format!(
            r#"{{"uuid":"{title}","categoryUuid":"001","state":"active","favIndex":0,
               "details":{{"loginFields":[{{"value":"{user}","designation":"username"}},{{"value":"{pw}","designation":"password"}}]}},
               "overview":{{"title":"{title}","url":"{url}"}}}}"#
        )
    }

    #[test]
    fn onepux_end_to_end_into_encrypted_vault() {
        let dir = tempfile::tempdir().unwrap();
        let vault_path = dir.path().join("v.opvault");
        let export_path = dir.path().join("1PasswordExport.1pux");

        let (mut s, sk) = VaultFile::create(&vault_path, PW, KdfParams::MINIMUM).unwrap();
        let personal = s.list_vaults().unwrap()[0].id;
        // Pre-existing login that the export duplicates (different case / www).
        let mut existing = op_core::model::ItemData::default();
        existing.title = "GitHub".into();
        existing.username = Some("Ana".into());
        existing.password = Some("gh-pass".into());
        existing.urls = vec!["https://www.github.com/".into()];
        s.create_item(personal, existing).unwrap();

        let many: Vec<String> =
            (0..300).map(|i| login(&format!("Site {i}"), "ana", &format!("pw-{i}"), &format!("https://s{i}.com"))).collect();
        write_1pux(
            &export_path,
            &format!("{},{}", login("GitHub", "ana", "gh-pass", "https://github.com/login"), many.join(",")),
            &login("Jira", "ana.work", "jira-pass", "https://jira.example.com"),
        );

        let report = read_import(&export_path).unwrap();
        assert_eq!(report.format, "1Password (1PUX)");
        assert_eq!(report.items.len(), 302);

        let res = commit(&mut s, report, personal, true, true).unwrap();
        assert_eq!(res.imported, 301);
        assert_eq!(res.duplicates_skipped, 1);
        assert_eq!(res.vaults_created, 1, "Personal is reused, Trabajo is created");

        // Reopen from disk: everything decrypts and the integrity manifest matches.
        let sk_text = sk.display();
        drop(s.lock());
        let s = VaultFile::open(&vault_path).unwrap().unlock(PW, &SecretKey::parse(&sk_text).unwrap()).unwrap();
        assert!(!s.integrity_warning(), "bulk insert must keep the manifest valid");
        let vaults = s.list_vaults().unwrap();
        let work = vaults.iter().find(|v| v.data.name == "Trabajo").unwrap();
        let work_items = s.list_items(Some(work.id)).unwrap();
        assert_eq!(work_items.len(), 1);
        assert_eq!(work_items[0].data.password.as_deref(), Some("jira-pass"));
        assert_eq!(s.list_items(None).unwrap().len(), 302);

        // The plaintext never reaches the vault file.
        let raw = std::fs::read(&vault_path).unwrap();
        assert!(!raw.windows(9).any(|w| w == b"jira-pass"));

        // Shredding the source export.
        assert!(wipe_file(&export_path));
        assert!(!export_path.exists());
    }

    #[test]
    fn folders_as_tags_and_bad_target() {
        let dir = tempfile::tempdir().unwrap();
        let export_path = dir.path().join("e.1pux");
        write_1pux(&export_path, &login("A", "u", "p1", "https://a.com"), &login("B", "u", "p2", "https://b.com"));
        let (mut s, _) = VaultFile::create(dir.path().join("v.opvault"), PW, KdfParams::MINIMUM).unwrap();
        let personal = s.list_vaults().unwrap()[0].id;

        assert!(commit(&mut s, read_import(&export_path).unwrap(), Uuid::new_v4(), false, true).is_err());
        assert!(s.list_items(None).unwrap().is_empty(), "nothing written on error");

        let res = commit(&mut s, read_import(&export_path).unwrap(), personal, false, true).unwrap();
        assert_eq!((res.imported, res.vaults_created), (2, 0));
        let items = s.list_items(None).unwrap();
        let b = items.iter().find(|i| i.data.title == "B").unwrap();
        assert_eq!(b.data.tags, vec!["Trabajo"]);
        assert_eq!(s.list_vaults().unwrap().len(), 1);
    }

    #[test]
    fn text_imports_still_size_checked() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("x.csv");
        std::fs::write(&p, "name,url,username,password\nA,https://a.com,u,p\n").unwrap();
        assert_eq!(read_import(&p).unwrap().items.len(), 1);
        let big = dir.path().join("big.csv");
        let f = std::fs::File::create(&big).unwrap();
        f.set_len(import::MAX_IMPORT_BYTES as u64 + 1).unwrap();
        assert!(read_import(&big).is_err());
    }

    /// Real account, credentials from the environment only; prints counts only.
    #[test]
    #[ignore = "network + real account"]
    fn live_onepassword_into_vault() {
        let env = |k: &str| std::env::var(k).unwrap_or_else(|_| panic!("{k} not set"));
        let creds = op_1password::Credentials {
            email: env("OP1P_EMAIL"),
            password: zeroize::Zeroizing::new(env("OP1P_PASSWORD")),
            secret_key: zeroize::Zeroizing::new(env("OP1P_SECRET_KEY")),
            sign_in_address: env("OP1P_ADDRESS"),
        };
        let op_1password::Login::Done(mut session) = op_1password::sign_in(creds, "0.1.0").map_err(|e| format!("{e:?}")).unwrap() else {
            panic!("TOTP required")
        };
        let vaults = session.download().unwrap();
        session.sign_out();
        let online: Vec<import::OnlineVault> = vaults
            .into_iter()
            .map(|v| import::OnlineVault {
                name: v.name,
                undecryptable: v.undecryptable,
                items: v.items.into_iter().map(|i| import::OnlineItem { template_uuid: i.template_uuid, created_at: i.created_at, updated_at: i.updated_at, overview: i.overview, details: i.details }).collect(),
            })
            .collect();
        let downloaded: usize = online.iter().map(|v| v.items.len()).sum();
        let report = import::report_from_online(&online);
        eprintln!("downloaded {downloaded}, converted {}, skipped {}, warnings {:?}", report.items.len(), report.skipped, report.warnings);
        let mut cats: HashMap<String, usize> = HashMap::new();
        for i in &report.items {
            *cats.entry(format!("{:?}", i.data.category)).or_default() += 1;
        }
        eprintln!("categories {cats:?}");
        eprintln!("with password {}", report.items.iter().filter(|i| i.data.password.as_deref().is_some_and(|p| !p.is_empty())).count());

        let dir = tempfile::tempdir().unwrap();
        let (mut s, _) = VaultFile::create(dir.path().join("v.opvault"), PW, KdfParams::MINIMUM).unwrap();
        let target = s.list_vaults().unwrap()[0].id;
        let r = commit(&mut s, report, target, true, true).unwrap();
        eprintln!("commit: {:?}", serde_json::to_string(&r).unwrap());
        eprintln!("items in vault {}, vaults {}", s.list_items(None).unwrap().len(), s.list_vaults().unwrap().len());
        let pk = s.list_items(None).unwrap().iter().filter(|i| i.data.passkey.as_ref().is_some_and(|p| !p.private_key.is_empty())).count();
        eprintln!("passkeys stored with key: {pk}");
    }
}
