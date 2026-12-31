//! SSH agent for the keys stored in the vault, on Windows' standard agent pipe
//! (`\\.\pipe\openssh-ssh-agent`), so the built-in `ssh`, `git` and `scp` use it with
//! no configuration. Every signature needs the user's approval in the app
//! (remembered per terminal for a few minutes); private keys never leave the app.
//!
//! The Windows "OpenSSH Authentication Agent" service owns the same pipe: when it is
//! running the agent can't start and the UI explains how to turn the service off.

use std::io::{Read, Write};
use std::sync::{Arc, Mutex};

use op_core::model::Category;
use op_core::ssh::{self, AgentKey, Request};
use serde::Serialize;
use tauri::{AppHandle, Manager, State};

use crate::pipe::{self, Client, PipeServer};
use crate::{AppState, CmdResult, VaultState, access, err, visible_vaults};

pub const PIPE: &str = r"\\.\pipe\openssh-ssh-agent";

static SERVER: Mutex<Option<PipeServer>> = Mutex::new(None);
static LAST_ERROR: Mutex<Option<String>> = Mutex::new(None);

/// Starts or stops the agent.
pub fn apply(app: &AppHandle, enabled: bool) {
    let mut server = SERVER.lock().unwrap();
    if let Some(s) = server.take() {
        s.stop();
    }
    *LAST_ERROR.lock().unwrap() = None;
    if !enabled {
        return;
    }
    let app2 = app.clone();
    match pipe::serve(PIPE, Arc::new(move |file, client| handle(file, client, &app2))) {
        Ok(s) => *server = Some(s),
        Err(e) => {
            let code = if e.raw_os_error() == Some(5) || e.raw_os_error() == Some(231) { "in_use" } else { "failed" };
            *LAST_ERROR.lock().unwrap() = Some(code.into());
        }
    }
}

fn keys(state: &AppState) -> Vec<AgentKey> {
    let g = state.lock();
    let VaultState::Unlocked(s) = &g.state else { return Vec::new() };
    let Ok(vaults) = visible_vaults(s, &g.settings) else { return Vec::new() };
    let ids: Vec<_> = vaults.iter().map(|v| v.id).collect();
    s.list_items(None)
        .unwrap_or_default()
        .into_iter()
        .filter(|i| ids.contains(&i.vault_id) && i.data.category == Category::SshKey && !i.data.archived)
        .filter_map(|i| Some(AgentKey { item: i.id, title: i.data.title.clone(), key: ssh::parse_item(&i.data).ok()? }))
        .collect()
}

fn handle(mut conn: std::fs::File, client: Client, app: &AppHandle) {
    let state = app.state::<AppState>().inner().clone();
    loop {
        let mut len = [0u8; 4];
        if conn.read_exact(&mut len).is_err() {
            return;
        }
        let n = u32::from_be_bytes(len) as usize;
        if n == 0 || n > ssh::MAX_MESSAGE {
            return;
        }
        let mut body = vec![0u8; n];
        if conn.read_exact(&mut body).is_err() {
            return;
        }
        // Listing keys needs an unlocked vault (bring the window up if not).
        if body.first() == Some(&11) && access::wait_unlocked(app).is_err() {
            if write(&mut conn, &[12, 0, 0, 0, 0]).is_err() {
                return;
            }
            continue;
        }
        let keys = keys(&state);
        let approved = match ssh::classify(&body, &keys) {
            Request::Sign { key } => access::authorize(app, "ssh", &client, &key.title).is_ok(),
            Request::List | Request::Other => false,
        };
        // The vault may have locked while waiting: re-read the keys.
        let keys = if approved { self::keys(&state) } else { keys };
        let resp = ssh::respond(&body, &keys, approved);
        if write(&mut conn, &resp).is_err() {
            return;
        }
    }
}

fn write(conn: &mut std::fs::File, body: &[u8]) -> std::io::Result<()> {
    conn.write_all(&(body.len() as u32).to_be_bytes())?;
    conn.write_all(body)?;
    conn.flush()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SshKeyInfo {
    id: uuid::Uuid,
    title: String,
    public_key: String,
    fingerprint: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SshStatus {
    enabled: bool,
    running: bool,
    error: Option<String>,
    keys: Vec<SshKeyInfo>,
    /// SSH key items that could not be read (encrypted without passphrase, unsupported…).
    unreadable: Vec<String>,
}

#[tauri::command]
pub fn ssh_status(state: State<'_, AppState>) -> CmdResult<SshStatus> {
    let enabled = state.lock().settings.ssh_agent;
    let running = SERVER.lock().unwrap().is_some();
    let error = LAST_ERROR.lock().unwrap().clone();
    let (keys, unreadable) = crate::with_visible(&state, |s, ids| {
        let mut ok = Vec::new();
        let mut bad = Vec::new();
        for i in s.list_items(None)?.into_iter().filter(|i| ids.contains(&i.vault_id) && i.data.category == Category::SshKey && !i.data.archived) {
            match ssh::parse_item(&i.data).and_then(|k| ssh::public_line(&k)) {
                Ok((public_key, fingerprint)) => ok.push(SshKeyInfo { id: i.id, title: i.data.title.clone(), public_key, fingerprint }),
                Err(_) => bad.push(i.data.title.clone()),
            }
        }
        Ok((ok, bad))
    })?;
    Ok(SshStatus { enabled, running, error, keys, unreadable })
}

/// Creates a new Ed25519 key item in the first vault. Returns its public key line.
#[tauri::command]
pub fn ssh_generate_key(app: AppHandle, state: State<'_, AppState>, title: String) -> CmdResult<String> {
    let title = title.trim().chars().take(120).collect::<String>();
    if title.is_empty() {
        return Err(err("invalid_params", "title required"));
    }
    let comment = format!("{}@openpassword", std::env::var("USERNAME").unwrap_or_else(|_| "user".into()));
    let public = crate::with_visible(&state, |s, ids| {
        let vault = s.list_vaults()?.into_iter().find(|v| ids.contains(&v.id)).ok_or_else(|| op_core::Error::NotFound("vault".into()))?;
        let data = ssh::generate_item(&title, &comment)?;
        let public = data.fields.iter().find(|f| f.label == "Public key").map(|f| f.value.clone()).unwrap_or_default();
        s.create_item(vault.id, data)?;
        Ok(public)
    })?;
    let _ = tauri::Emitter::emit(&app, "vault-synced", ());
    Ok(public)
}
