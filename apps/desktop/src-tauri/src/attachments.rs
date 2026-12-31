//! Attachment commands. File contents are read and written here, in Rust; the UI only
//! receives redacted item data (names and sizes, never the per-file keys).

use std::path::Path;

use op_core::attachments::MAX_ATTACHMENT_BYTES;
use op_core::model::Item;
use tauri::AppHandle;
use tauri::State;
use tauri_plugin_dialog::DialogExt;
use uuid::Uuid;

use crate::{AppState, CmdResult, ensure_visible, err, with_visible};

/// Item as sent to the UI.
pub(crate) fn redacted(item: Item) -> Item {
    Item { data: item.data.redacted(), ..item }
}

fn mime_for(name: &str) -> Option<String> {
    let ext = Path::new(name).extension()?.to_str()?.to_ascii_lowercase();
    let m = match ext.as_str() {
        "pdf" => "application/pdf",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "txt" | "log" => "text/plain",
        "csv" => "text/csv",
        "json" => "application/json",
        "zip" => "application/zip",
        "doc" | "docx" => "application/msword",
        "xls" | "xlsx" => "application/vnd.ms-excel",
        "pem" | "key" | "crt" | "cer" => "application/x-pem-file",
        _ => return None,
    };
    Some(m.into())
}

/// Lets the user pick a file and attaches it (encrypted) to the item.
#[tauri::command]
pub(crate) async fn attachment_add(app: AppHandle, state: State<'_, AppState>, item_id: Uuid) -> CmdResult<Option<Item>> {
    with_visible(&state, |s, vis| ensure_visible(vis, &s.get_item(item_id)?.vault_id))?;
    let st = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let Some(path) = app.dialog().file().set_title("Attach file").blocking_pick_file().and_then(|p| p.into_path().ok()) else {
            return Ok(None);
        };
        let size = std::fs::metadata(&path).map_err(|e| err("io", e.to_string()))?.len();
        if size > MAX_ATTACHMENT_BYTES as u64 {
            return Err(err("file_too_large", "file is too large"));
        }
        let bytes = zeroize::Zeroizing::new(std::fs::read(&path).map_err(|e| err("io", e.to_string()))?);
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let item = with_visible(&st, |s, vis| {
            ensure_visible(vis, &s.get_item(item_id)?.vault_id)?;
            s.add_attachment(item_id, &name, mime_for(&name), &bytes)
        })?;
        Ok(Some(redacted(item)))
    })
    .await
    .map_err(|e| err("internal", e.to_string()))?
}

/// Decrypts an attachment and saves it where the user chooses.
#[tauri::command]
pub(crate) async fn attachment_save(app: AppHandle, state: State<'_, AppState>, item_id: Uuid, file_id: Uuid) -> CmdResult<bool> {
    let name = with_visible(&state, |s, vis| {
        let it = s.get_item(item_id)?;
        ensure_visible(vis, &it.vault_id)?;
        it.data.attachments.iter().find(|a| a.id == file_id).map(|a| a.name.clone()).ok_or_else(|| op_core::Error::NotFound("file".into()))
    })?;
    let st = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let Some(path) = app.dialog().file().set_title("Save file").set_file_name(&name).blocking_save_file().and_then(|p| p.into_path().ok())
        else {
            return Ok(false);
        };
        let (_, bytes) = with_visible(&st, |s, vis| {
            ensure_visible(vis, &s.get_item(item_id)?.vault_id)?;
            s.attachment(item_id, file_id)
        })?;
        crate::transfer::write_atomic(&path, &bytes).map_err(|e| err("io", e.to_string()))?;
        Ok(true)
    })
    .await
    .map_err(|e| err("internal", e.to_string()))?
}

#[tauri::command]
pub(crate) fn attachment_remove(state: State<'_, AppState>, item_id: Uuid, file_id: Uuid) -> CmdResult<Item> {
    with_visible(&state, |s, vis| {
        ensure_visible(vis, &s.get_item(item_id)?.vault_id)?;
        s.remove_attachment(item_id, file_id).map(redacted)
    })
}
