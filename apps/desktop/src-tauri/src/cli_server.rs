//! Server side of the `opw` command-line tool.
//!
//! Protocol: one JSON object per line in each direction over this user's named pipe
//! (`\\.\pipe\openpassword-cli-<user>`). Reading anything from the vault needs the
//! user's approval in the app for the calling terminal (see `access`); listing
//! titles needs it too, only `status` and `generate` don't.
//!
//! Secret references: `opw://<vault>/<item>/<field>` (also `op://…` with an optional
//! section segment, so 1Password references keep working). Vault and item match by
//! id or name (case-insensitive) and must be unambiguous.

use std::io::{BufRead, BufReader, Read, Write};
use std::sync::{Arc, Mutex};

use op_core::generator::{self, GeneratorOptions};
use op_core::model::{FieldKind, Item, Vault};
use op_core::totp::Totp;
use serde::Deserialize;
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};
use zeroize::Zeroizing;

use crate::pipe::{self, Client, PipeServer};
use crate::{AppState, VaultState, access, visible_vaults};

static SERVER: Mutex<Option<PipeServer>> = Mutex::new(None);
const MAX_LINE: usize = 64 * 1024;

pub fn apply(app: &AppHandle, enabled: bool) {
    let mut server = SERVER.lock().unwrap();
    if let Some(s) = server.take() {
        s.stop();
    }
    if enabled {
        let app2 = app.clone();
        if let Ok(s) = pipe::serve(&pipe::cli_pipe_name(), Arc::new(move |file, client| handle(file, client, &app2))) {
            *server = Some(s);
        }
    }
}

pub fn running() -> bool {
    SERVER.lock().unwrap().is_some()
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Req {
    cmd: String,
    vault: String,
    item: String,
    field: String,
    r#ref: String,
    refs: Vec<String>,
    length: Option<usize>,
    symbols: Option<bool>,
}

fn handle(conn: std::fs::File, client: Client, app: &AppHandle) {
    let mut writer = match conn.try_clone() {
        Ok(w) => w,
        Err(_) => return,
    };
    let mut reader = BufReader::new(conn);
    let mut approved = false;
    loop {
        let mut line = Zeroizing::new(String::new());
        match reader.by_ref().take(MAX_LINE as u64).read_line(&mut line) {
            Ok(0) | Err(_) => return,
            Ok(_) => {}
        }
        let resp = match serde_json::from_str::<Req>(&line) {
            Ok(req) => {
                let needs_auth = !matches!(req.cmd.as_str(), "status" | "generate");
                if needs_auth && !approved {
                    match access::authorize(app, "cli", &client, &client.parent_exe) {
                        Ok(()) => approved = true,
                        Err(code) => {
                            let _ = writeln!(writer, "{}", json!({ "ok": false, "code": code }));
                            continue;
                        }
                    }
                }
                match run(&req, app) {
                    Ok(data) => json!({ "ok": true, "data": data }),
                    Err(code) => json!({ "ok": false, "code": code }),
                }
            }
            Err(_) => json!({ "ok": false, "code": "bad_request" }),
        };
        let out = Zeroizing::new(resp.to_string());
        if writeln!(writer, "{}", out.as_str()).is_err() || writer.flush().is_err() {
            return;
        }
    }
}

fn run(req: &Req, app: &AppHandle) -> Result<Value, String> {
    let state = app.state::<AppState>().inner().clone();
    match req.cmd.as_str() {
        "status" => {
            let g = state.lock();
            let s = match &g.state {
                VaultState::Unlocked(_) => "unlocked",
                VaultState::Locked(_) | VaultState::Busy => "locked",
                VaultState::Empty => "empty",
            };
            Ok(json!({ "state": s, "app": "OpenPassword", "version": env!("CARGO_PKG_VERSION") }))
        }
        "generate" => {
            let opts = GeneratorOptions {
                length: req.length.unwrap_or(24).clamp(8, 128),
                lowercase: true,
                uppercase: true,
                digits: true,
                symbols: req.symbols.unwrap_or(true),
                avoid_ambiguous: true,
            };
            generator::generate_password(&opts).map(|p| json!(p.as_str())).map_err(|_| "internal".to_string())
        }
        "list" => with_items(&state, |vaults, items| {
            let vault = if req.vault.is_empty() { None } else { Some(find_vault(vaults, &req.vault)?.id) };
            Ok(json!(items
                .iter()
                .filter(|i| vault.is_none_or(|v| i.vault_id == v) && !i.data.archived)
                .map(|i| json!({
                    "id": i.id, "title": i.data.title, "category": i.data.category,
                    "vault": vaults.iter().find(|v| v.id == i.vault_id).map(|v| v.data.name.clone()),
                    "username": i.data.username, "urls": i.data.urls,
                }))
                .collect::<Vec<_>>()))
        }),
        "get" => with_items(&state, |vaults, items| {
            let item = find_item(vaults, items, &req.vault, &req.item)?;
            if !req.field.is_empty() {
                return Ok(json!(field_value(item, &req.field)?));
            }
            let d = item.data.redacted();
            Ok(json!({
                "id": item.id, "title": d.title, "category": d.category,
                "vault": vaults.iter().find(|v| v.id == item.vault_id).map(|v| v.data.name.clone()),
                "username": d.username, "password": d.password, "urls": d.urls, "notes": d.notes, "tags": d.tags,
                "totp": d.otp.as_deref().and_then(|o| Totp::parse(o).ok()).map(|t| t.now().0),
                "fields": d.fields.iter().map(|f| json!({ "label": f.label, "kind": f.kind, "value": f.value })).collect::<Vec<_>>(),
            }))
        }),
        "read" => with_items(&state, |vaults, items| resolve(vaults, items, &req.r#ref).map(Value::String)),
        "resolve" => with_items(&state, |vaults, items| {
            if req.refs.len() > 500 {
                return Err("too_many".into());
            }
            let mut out = serde_json::Map::new();
            for r in &req.refs {
                out.insert(r.clone(), Value::String(resolve(vaults, items, r)?));
            }
            Ok(Value::Object(out))
        }),
        _ => Err("unknown".into()),
    }
}

fn with_items(state: &AppState, f: impl FnOnce(&[Vault], &[Item]) -> Result<Value, String>) -> Result<Value, String> {
    let mut g = state.lock();
    g.last_activity = std::time::Instant::now();
    let settings = g.settings.clone();
    let VaultState::Unlocked(s) = &g.state else { return Err("locked".into()) };
    let vaults = visible_vaults(s, &settings).map_err(|_| "internal")?;
    let ids: Vec<_> = vaults.iter().map(|v| v.id).collect();
    let items: Vec<Item> = s.list_items(None).map_err(|_| "internal")?.into_iter().filter(|i| ids.contains(&i.vault_id)).collect();
    f(&vaults, &items)
}

fn find_vault<'a>(vaults: &'a [Vault], key: &str) -> Result<&'a Vault, String> {
    let k = key.trim();
    let hits: Vec<&Vault> = vaults.iter().filter(|v| v.id.to_string() == k || v.data.name.eq_ignore_ascii_case(k)).collect();
    match hits.len() {
        1 => Ok(hits[0]),
        0 => Err(format!("vault_not_found:{k}")),
        _ => Err(format!("vault_ambiguous:{k}")),
    }
}

fn find_item<'a>(vaults: &[Vault], items: &'a [Item], vault: &str, key: &str) -> Result<&'a Item, String> {
    let k = key.trim();
    let vault = if vault.trim().is_empty() { None } else { Some(find_vault(vaults, vault)?.id) };
    let hits: Vec<&Item> = items
        .iter()
        .filter(|i| vault.is_none_or(|v| i.vault_id == v))
        .filter(|i| i.id.to_string() == k || i.data.title.eq_ignore_ascii_case(k))
        .collect();
    match hits.len() {
        1 => Ok(hits[0]),
        0 => Err(format!("item_not_found:{k}")),
        _ => Err(format!("item_ambiguous:{k}")),
    }
}

fn field_value(item: &Item, field: &str) -> Result<String, String> {
    let d = &item.data;
    let f = field.trim().to_lowercase();
    let v = match f.as_str() {
        "password" | "contraseña" => d.password.clone(),
        "username" | "user" | "usuario" => d.username.clone(),
        "title" | "name" => Some(d.title.clone()),
        "notes" | "notesplain" | "notas" => d.notes.clone(),
        "url" | "website" | "sitio" => d.urls.first().cloned(),
        "otp" | "totp" | "one-time password" | "one_time_password" | "code" => {
            d.otp.as_deref().and_then(|o| Totp::parse(o).ok()).map(|t| t.now().0)
                .or_else(|| d.fields.iter().find(|x| x.kind == FieldKind::Otp).and_then(|x| Totp::parse(&x.value).ok()).map(|t| t.now().0))
        }
        "public key" | "public_key" => d.fields.iter().find(|x| x.label.eq_ignore_ascii_case("public key")).map(|x| x.value.clone()),
        _ => None,
    };
    v.or_else(|| {
        d.fields.iter().find(|x| x.label.trim().eq_ignore_ascii_case(field.trim()) || x.id.to_string() == field.trim()).map(|x| {
            if x.kind == FieldKind::Otp { Totp::parse(&x.value).map(|t| t.now().0).unwrap_or_else(|_| x.value.clone()) } else { x.value.clone() }
        })
    })
    .filter(|v| !v.is_empty())
    .ok_or_else(|| format!("field_not_found:{field}"))
}

/// Resolves `opw://vault/item/field` (or `op://vault/item/[section/]field`).
fn resolve(vaults: &[Vault], items: &[Item], reference: &str) -> Result<String, String> {
    let r = reference.trim();
    let rest = r.strip_prefix("opw://").or_else(|| r.strip_prefix("op://")).ok_or_else(|| format!("bad_reference:{r}"))?;
    let parts: Vec<String> = rest.split('/').map(percent_decode).collect();
    let (vault, item, field) = match parts.as_slice() {
        [v, i, f] => (v, i, f),
        [v, i, _section, f] => (v, i, f),
        _ => return Err(format!("bad_reference:{r}")),
    };
    // `?attribute=otp` (1Password syntax) on the field segment.
    let (field, attr) = field.split_once("?attribute=").map_or((field.as_str(), None), |(f, a)| (f, Some(a)));
    let it = find_item(vaults, items, vault, item)?;
    field_value(it, if attr == Some("otp") || attr == Some("totp") { "otp" } else { field })
}

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%'
            && i + 2 < b.len()
            && s.is_char_boundary(i + 3)
            && let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16)
        {
            out.push(v);
            i += 3;
            continue;
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use op_core::model::{Field, ItemData, VaultData};

    fn fixture() -> (Vec<Vault>, Vec<Item>) {
        let v = |name: &str| Vault { id: uuid::Uuid::new_v4(), created_at: 0, updated_at: 0, revision: 0, data: VaultData { name: name.into(), icon: None, safe_for_travel: true, group: None } };
        let vaults = vec![v("Personal"), v("Work Stuff")];
        let mut d = ItemData::default();
        d.title = "GitHub".into();
        d.username = Some("alice".into());
        d.password = Some("s3cret".into());
        d.otp = Some("JBSWY3DPEHPK3PXP".into());
        d.fields.push(Field { id: uuid::Uuid::new_v4(), label: "API token".into(), kind: FieldKind::Concealed, value: "tok-123".into() });
        let item = |vault: uuid::Uuid, data: ItemData| Item { id: uuid::Uuid::new_v4(), vault_id: vault, created_at: 0, updated_at: 0, revision: 0, data };
        let mut d2 = ItemData::default();
        d2.title = "github".into();
        let items = vec![item(vaults[1].id, d), item(vaults[0].id, d2)];
        (vaults, items)
    }

    #[test]
    fn references_resolve() {
        let (v, i) = fixture();
        assert_eq!(resolve(&v, &i, "opw://Work Stuff/GitHub/password").unwrap(), "s3cret");
        assert_eq!(resolve(&v, &i, "op://work%20stuff/github/username").unwrap(), "alice");
        assert_eq!(resolve(&v, &i, "op://Work Stuff/GitHub/section/API token").unwrap(), "tok-123");
        assert_eq!(resolve(&v, &i, "opw://Work Stuff/GitHub/totp").unwrap().len(), 6);
        assert_eq!(resolve(&v, &i, "op://Work Stuff/GitHub/one-time password?attribute=otp").unwrap().len(), 6);
        assert!(resolve(&v, &i, "opw://Personal/GitHub/password").unwrap_err().starts_with("field_not_found"));
        assert!(resolve(&v, &i, "opw://Nope/GitHub/password").unwrap_err().starts_with("vault_not_found"));
        assert!(resolve(&v, &i, "https://x").unwrap_err().starts_with("bad_reference"));
        // Same title in two vaults: ambiguous without a vault.
        assert!(find_item(&v, &i, "", "github").unwrap_err().starts_with("item_ambiguous"));
    }
}
