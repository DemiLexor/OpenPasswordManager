//! Travel Mode commands (see `op_core::travel` for how the vaults leave the device).
//!
//! The capsule with the hidden vaults can be kept on this computer (it opens only with
//! the return code, never with the master password) and/or saved elsewhere (USB
//! drive, cloud folder). Turning Travel Mode on also deletes the local automatic
//! backups, which contain the hidden vaults and open with the master password.

use std::path::PathBuf;

use serde::Serialize;
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;
use zeroize::Zeroizing;

use crate::{AppState, CmdResult, VaultState, err, keychain, lan, transfer};

const CAPSULE: &str = "travel.opcapsule";
/// Cache entries that say nothing about items and survive Travel Mode.
const KEEP_CACHES: &[&str] = &["browser-pairings"];

fn capsule_path(state: &AppState) -> PathBuf {
    state.data_dir.join(CAPSULE)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TravelStatus {
    active: bool,
    since: Option<i64>,
    hidden_vaults: usize,
    /// Vaults that would be removed if Travel Mode were turned on now.
    to_hide: Vec<String>,
    capsule_on_device: bool,
}

#[tauri::command]
pub fn travel_status(state: State<'_, AppState>) -> CmdResult<TravelStatus> {
    let local = capsule_path(&state).exists();
    crate::with_session(&state, |s| {
        let info = s.travel_info()?;
        let to_hide = s.list_vaults()?.into_iter().filter(|v| !v.data.safe_for_travel).map(|v| v.data.name.clone()).collect();
        Ok(TravelStatus {
            active: info.is_some(),
            since: info.as_ref().map(|i| i.since),
            hidden_vaults: info.map_or(0, |i| i.hidden_vaults),
            to_hide,
            capsule_on_device: local,
        })
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TravelEnabled {
    code: String,
    hidden_vaults: usize,
    hidden_items: usize,
    saved_copy: Option<String>,
}

fn set_travel_flag(state: &AppState, on: bool) {
    let mut g = state.lock();
    g.settings.travel_mode = on;
    if let VaultState::Unlocked(s) = &g.state {
        let _ = s.set_settings_blob(&g.settings.to_vault());
    }
}

/// Turns Travel Mode on. `keep_on_device`: keep the capsule here; `save_copy`: ask
/// where to save a copy. At least one of them, or another synced device, is needed
/// to get the hidden vaults back.
#[tauri::command]
pub async fn travel_enable(
    app: AppHandle,
    state: State<'_, AppState>,
    master_password: String,
    keep_on_device: bool,
    save_copy: bool,
) -> CmdResult<TravelEnabled> {
    let master_password = Zeroizing::new(master_password);
    let st = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        // Ask for the destination first: nothing is removed if the user cancels.
        let copy_to = if save_copy {
            let name = format!("OpenPassword-viaje-{}.opcapsule", chrono_date());
            Some(
                app.dialog()
                    .file()
                    .set_file_name(&name)
                    .add_filter("OpenPassword", &["opcapsule"])
                    .blocking_save_file()
                    .and_then(|p| p.into_path().ok())
                    .ok_or_else(|| err("canceled", "canceled"))?,
            )
        } else {
            None
        };
        let mut g = st.lock();
        g.last_activity = std::time::Instant::now();
        let dirs = g.settings.backup_dirs(&st.backups_dir);
        let VaultState::Unlocked(s) = &mut g.state else { return Err(err("locked", "vault is locked")) };
        let sk = keychain::load(&s.account_id()).ok_or_else(|| err("secret_key_required", "secret key required"))?;
        s.verify_credentials(&master_password, &sk)?;
        let t = s.travel_enable(KEEP_CACHES)?;
        let mut saved = None;
        if let Some(p) = &copy_to {
            // If the copy can't be written the capsule is kept here instead (below).
            if std::fs::write(p, &t.capsule).is_ok() {
                saved = Some(p.display().to_string());
            }
        }
        if keep_on_device || saved.is_none() {
            std::fs::write(capsule_path(&st), &t.capsule).map_err(|e| err("io", e.to_string()))?;
        }
        // Local snapshots hold the hidden vaults: only the first (local) folder is
        // purged; a mirror on an external drive is the user's own copy at home.
        if let Some(local) = dirs.first() {
            transfer::purge_auto_backups(local);
        }
        drop(g);
        set_travel_flag(&st, true);
        Ok(TravelEnabled {
            code: t.code.display().to_string(),
            hidden_vaults: t.hidden_vaults,
            hidden_items: t.hidden_items,
            saved_copy: saved,
        })
    })
    .await
    .map_err(|e| err("internal", e.to_string()))?
}

fn chrono_date() -> String {
    // YYYY-MM-DD without pulling a date crate.
    let days = op_core::now_unix() / 86_400;
    let (y, m, d) = civil_from_days(days);
    format!("{y:04}-{m:02}-{d:02}")
}

/// Howard Hinnant's days-to-civil algorithm.
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

/// Turns Travel Mode off.
/// * `code` given: opens the capsule (the one on this device, or one picked from a
///   file when `pick_file` is set) and puts the vaults back.
/// * no code: the vaults come back from another device of the account (LAN sync).
#[tauri::command]
pub async fn travel_disable(app: AppHandle, state: State<'_, AppState>, code: Option<String>, pick_file: bool) -> CmdResult<usize> {
    let code = code.filter(|c| !c.trim().is_empty()).map(Zeroizing::new);
    let st = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let restored = match &code {
            Some(code) => {
                let path = if pick_file {
                    app.dialog()
                        .file()
                        .add_filter("OpenPassword", &["opcapsule"])
                        .blocking_pick_file()
                        .and_then(|p| p.into_path().ok())
                        .ok_or_else(|| err("canceled", "canceled"))?
                } else {
                    capsule_path(&st)
                };
                let capsule = std::fs::read(&path).map_err(|_| err("travel_no_capsule", "capsule not found"))?;
                let stats = crate::with_session(&st, |s| s.travel_restore(&capsule, code))?;
                let _ = std::fs::remove_file(capsule_path(&st));
                stats.applied
            }
            None => {
                crate::with_session(&st, |s| s.travel_end_from_devices())?;
                // Keep the local capsule until the vaults are back from the other device.
                0
            }
        };
        set_travel_flag(&st, false);
        lan::sync_soon(&st.lock().lan);
        Ok(restored)
    })
    .await
    .map_err(|e| err("internal", e.to_string()))?
}

#[cfg(test)]
mod tests {
    #[test]
    fn civil_dates() {
        assert_eq!(super::civil_from_days(0), (1970, 1, 1));
        assert_eq!(super::civil_from_days(20_819), (2027, 1, 1));
        assert_eq!(super::civil_from_days(11_016), (2000, 2, 29));
    }
}
