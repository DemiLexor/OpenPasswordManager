//! Secret-aware clipboard: excluded from Windows clipboard history and cloud sync,
//! cleared automatically after a timeout, and cleared on exit, but only if it
//! still holds the secret we copied (never wipes something the user copied later).

use std::sync::Mutex;
use std::time::Duration;

use arboard::Clipboard;
use zeroize::Zeroizing;

/// Last secret we placed on the clipboard (to recognise it later).
static LAST: Mutex<Option<Zeroizing<String>>> = Mutex::new(None);

pub fn copy_and_clear(text: String, clear_after_secs: u32) -> Result<(), String> {
    let text = Zeroizing::new(text);
    let mut cb = Clipboard::new().map_err(|e| e.to_string())?;
    set_secret(&mut cb, &text)?;
    *LAST.lock().unwrap_or_else(|p| p.into_inner()) = Some(text.clone());

    if clear_after_secs > 0 {
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(u64::from(clear_after_secs)));
            clear_if_ours(Some(&text));
        });
    }
    Ok(())
}

/// Clears the clipboard if it still contains `expected` (or our last secret when `None`).
pub fn clear_if_ours(expected: Option<&str>) {
    let mut last = LAST.lock().unwrap_or_else(|p| p.into_inner());
    let Some(ours) = expected.map(str::to_string).map(Zeroizing::new).or_else(|| last.clone()) else { return };
    if let Ok(mut cb) = Clipboard::new() {
        let current = cb.get_text().map(Zeroizing::new);
        if current.as_ref().is_ok_and(|c| c.as_str() == ours.as_str()) {
            let _ = cb.clear();
            *last = None;
        }
    }
}

#[cfg(windows)]
fn set_secret(cb: &mut Clipboard, text: &str) -> Result<(), String> {
    use arboard::SetExtWindows;
    cb.set().exclude_from_history().exclude_from_cloud().text(text).map_err(|e| e.to_string())
}

#[cfg(not(windows))]
fn set_secret(cb: &mut Clipboard, text: &str) -> Result<(), String> {
    cb.set_text(text).map_err(|e| e.to_string())
}
