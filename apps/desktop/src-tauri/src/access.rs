//! User approval for local developer tools (SSH agent, `opw` CLI).
//!
//! A request from a process is shown in the app ("ssh.exe in Windows Terminal wants
//! to use «Server key»"). An approval is remembered for the *terminal* the request
//! came from (parent process + its start time, as reported by Windows) for the
//! configured minutes, and forgotten when the vault locks. While the vault is locked
//! the window is brought up so the user can unlock it first.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, mpsc};
use std::time::{Duration, Instant};

use serde_json::json;
use tauri::{AppHandle, Emitter, Manager};

use crate::pipe::Client;
use crate::{AppState, VaultState};

const WAIT: Duration = Duration::from_secs(90);

#[derive(Default)]
struct Access {
    pending: Mutex<HashMap<String, mpsc::Sender<bool>>>,
    grants: Mutex<HashMap<String, Instant>>,
}

static ACCESS: LazyLock<Access> = LazyLock::new(Access::default);

/// Forgets every approval (called when the vault locks).
pub fn clear_grants() {
    ACCESS.grants.lock().unwrap().clear();
}

fn unlocked(state: &AppState) -> bool {
    matches!(state.lock().state, VaultState::Unlocked(_))
}

/// Waits until the vault is unlocked, bringing the window up so the user can do it.
pub fn wait_unlocked(app: &AppHandle) -> Result<(), &'static str> {
    let state = app.state::<AppState>().inner().clone();
    if unlocked(&state) {
        return Ok(());
    }
    crate::show_main_window(app);
    let until = Instant::now() + WAIT;
    while Instant::now() < until {
        std::thread::sleep(Duration::from_millis(400));
        if unlocked(&state) {
            return Ok(());
        }
    }
    Err("locked")
}

/// Asks the user (once per terminal and period) to allow `client` to use `target`.
pub fn authorize(app: &AppHandle, kind: &'static str, client: &Client, target: &str) -> Result<(), &'static str> {
    wait_unlocked(app)?;
    let state = app.state::<AppState>().inner().clone();
    let minutes = state.lock().settings.dev_approval_minutes;
    let key = format!("{kind}|{}", client.scope());
    if let Some(until) = ACCESS.grants.lock().unwrap().get(&key)
        && Instant::now() < *until
    {
        return Ok(());
    }
    let id = uuid::Uuid::new_v4().to_string();
    let (tx, rx) = mpsc::channel();
    ACCESS.pending.lock().unwrap().insert(id.clone(), tx);
    crate::show_main_window(app);
    let _ = app.emit("dev-access-request", json!({
        "id": id, "kind": kind, "exe": client.exe, "pid": client.pid, "parent": client.parent_exe, "target": target, "minutes": minutes,
    }));
    let answer = rx.recv_timeout(WAIT).unwrap_or(false);
    ACCESS.pending.lock().unwrap().remove(&id);
    let _ = app.emit("dev-access-closed", json!({ "id": id }));
    if !answer {
        return Err("denied");
    }
    if minutes > 0 {
        ACCESS.grants.lock().unwrap().insert(key, Instant::now() + Duration::from_secs(u64::from(minutes) * 60));
    }
    Ok(())
}

#[tauri::command]
pub fn dev_access_respond(id: String, approve: bool) {
    if let Some(tx) = ACCESS.pending.lock().unwrap().remove(&id) {
        let _ = tx.send(approve);
    }
}
