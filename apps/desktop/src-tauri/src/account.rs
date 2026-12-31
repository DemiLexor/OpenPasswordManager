//! Account management: Secret Key (masked, reveal/copy), setup QR code for a new
//! device, and the recovery code. Every action that exposes a credential asks for
//! the master password again.

use std::time::Instant;

use op_core::recovery::RecoveryStatus;
use op_core::{Error as CoreError, SecretKey, Session, VaultFile};
use serde::Serialize;
use tauri::{AppHandle, State};
use zeroize::Zeroizing;

use crate::{AppState, CmdResult, VaultState, adopt_vault_settings, clipboard, err, keychain, refresh_backups, with_session};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AccountInfo {
    /// First group of the Secret Key (`OP1-XXXXX`), or `None` if it isn't saved here.
    secret_key_hint: Option<String>,
    recovery: RecoveryStatus,
}

#[tauri::command]
pub(crate) fn account_info(state: State<'_, AppState>) -> CmdResult<AccountInfo> {
    with_session(&state, |s| {
        let hint = keychain::load(&s.account_id()).map(|sk| sk.display().chars().take(9).collect());
        Ok(AccountInfo { secret_key_hint: hint, recovery: s.recovery_status()? })
    })
}

/// Runs `f` with the session after re-checking the master password (on a worker thread,
/// the KDF is slow).
async fn verified<T: Send + 'static>(
    state: &State<'_, AppState>,
    master_password: String,
    f: impl FnOnce(&mut Session, &SecretKey, &str) -> op_core::Result<T> + Send + 'static,
) -> CmdResult<T> {
    let pw = Zeroizing::new(master_password);
    let st = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        with_session(&st, |s| {
            let sk = keychain::load(&s.account_id()).ok_or(CoreError::InvalidSecretKey)?;
            s.verify_credentials(&pw, &sk)?;
            f(s, &sk, &pw)
        })
    })
    .await
    .map_err(|e| err("internal", e.to_string()))?
}

#[tauri::command]
pub(crate) async fn copy_secret_key(state: State<'_, AppState>, master_password: String) -> CmdResult<()> {
    let secs = state.lock().settings.clipboard_clear_seconds;
    let text = verified(&state, master_password, |_, sk, _| Ok(sk.display().to_string())).await?;
    clipboard::copy_and_clear(text, secs).map_err(|e| err("clipboard", e))
}

/// QR code (SVG) with what a new device needs besides the master password: the
/// account id and the Secret Key. Shown only after re-entering the master password.
#[tauri::command]
pub(crate) async fn setup_code(state: State<'_, AppState>, master_password: String) -> CmdResult<String> {
    verified(&state, master_password, |s, sk, _| {
        let payload = Zeroizing::new(format!("openpassword://setup?v=1&account={}&key={}", s.account_id(), sk.display().as_str()));
        let code = qrcode::QrCode::with_error_correction_level(payload.as_bytes(), qrcode::EcLevel::M)
            .map_err(|e| CoreError::InvalidParams(e.to_string()))?;
        Ok(code
            .render::<qrcode::render::svg::Color<'_>>()
            .min_dimensions(200, 200)
            .quiet_zone(true)
            .dark_color(qrcode::render::svg::Color("#000000"))
            .light_color(qrcode::render::svg::Color("#ffffff"))
            .build())
    })
    .await
}

#[tauri::command]
pub(crate) async fn recovery_create(state: State<'_, AppState>, master_password: String) -> CmdResult<String> {
    verified(&state, master_password, |s, sk, pw| Ok(s.create_recovery_code(pw, sk)?.display().to_string())).await
}

#[tauri::command]
pub(crate) async fn recovery_remove(state: State<'_, AppState>, master_password: String) -> CmdResult<()> {
    verified(&state, master_password, |s, sk, pw| s.remove_recovery_code(pw, sk)).await
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RecoveredCredentials {
    secret_key: String,
    recovery_code: String,
}

/// Whether the locked vault has a recovery code (to offer "Forgot your password?").
#[tauri::command]
pub(crate) fn recovery_available(state: State<'_, AppState>) -> bool {
    matches!(&state.lock().state, VaultState::Locked(f) if f.has_recovery_code())
}

/// Unlocks with the recovery code, sets a new master password and returns the new
/// Secret Key and recovery code (the used code stops working). Throttled like unlock.
#[tauri::command]
pub(crate) async fn recover_account(app: AppHandle, state: State<'_, AppState>, code: String, new_password: String) -> CmdResult<RecoveredCredentials> {
    let (code, new_password) = (Zeroizing::new(code), Zeroizing::new(new_password));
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
    let res = tauri::async_runtime::spawn_blocking(move || file.recover(&code, &new_password))
        .await
        .map_err(|e| err("internal", e.to_string()))?;
    let mut g = state.lock();
    match res {
        Ok(r) => {
            let account = r.session.account_id();
            // Replace any stored (forgotten) Secret Key with the new one.
            let _ = keychain::store(&account, &r.secret_key);
            let out = RecoveredCredentials {
                secret_key: r.secret_key.display().to_string(),
                recovery_code: r.recovery_code.display().to_string(),
            };
            g.failed_unlocks = 0;
            g.retry_after = None;
            g.state = VaultState::Unlocked(r.session);
            g.last_activity = Instant::now();
            adopt_vault_settings(&app, &mut g);
            // Old automatic backups open with the old credentials: replace them.
            refresh_backups(&g, &state.backups_dir);
            Ok(out)
        }
        Err(e) => {
            if matches!(e, CoreError::InvalidCredentials) {
                g.failed_unlocks += 1;
                if g.failed_unlocks >= 3 {
                    let secs = (5u64 << (g.failed_unlocks - 3).min(6)).min(300);
                    g.retry_after = Some(Instant::now() + std::time::Duration::from_secs(secs));
                }
            }
            g.state = match VaultFile::open(&state.vault_path) {
                Ok(f) => VaultState::Locked(f),
                Err(_) => VaultState::Empty,
            };
            Err(e.into())
        }
    }
}
