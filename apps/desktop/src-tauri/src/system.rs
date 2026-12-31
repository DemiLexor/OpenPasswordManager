//! OS signals that must lock the vault: Windows session lock (Win+L, lock screen
//! after sleep, fast user switching) and system suspend/resume.

use std::time::{Duration, SystemTime};

/// True while the interactive desktop is the secure (lock) desktop.
#[cfg(windows)]
pub fn is_session_locked() -> bool {
    use windows_sys::Win32::System::StationsAndDesktops::{CloseDesktop, DESKTOP_SWITCHDESKTOP, OpenInputDesktop, SwitchDesktop};
    // SAFETY: plain Win32 calls with no pointers; the handle is closed before returning.
    unsafe {
        let desk = OpenInputDesktop(0, 0, DESKTOP_SWITCHDESKTOP);
        if desk.is_null() {
            return true; // the input desktop is Winlogon's: the session is locked
        }
        // SwitchDesktop fails when our session is not the active one (locked / switched user).
        let ok = SwitchDesktop(desk) != 0;
        CloseDesktop(desk);
        !ok
    }
}

#[cfg(not(windows))]
pub fn is_session_locked() -> bool {
    false
}

/// Detects that the machine was suspended: the wall clock jumped much further than
/// the time we slept.
pub struct SuspendDetector {
    last: SystemTime,
}

impl SuspendDetector {
    pub fn new() -> Self {
        SuspendDetector { last: SystemTime::now() }
    }

    pub fn resumed(&mut self, expected: Duration) -> bool {
        let now = SystemTime::now();
        let gap = now.duration_since(self.last).unwrap_or_default();
        self.last = now;
        gap > expected + Duration::from_secs(30)
    }
}

/// Native WebView2 hardening (defence in depth on top of incognito mode):
/// no form autofill, no password autosave, no status bar showing link targets,
/// and in release builds no DevTools, browser context menu or browser shortcuts
/// (F5 reload, Ctrl+P, Ctrl+Shift+I...).
#[cfg(windows)]
pub fn harden_webview(window: &tauri::WebviewWindow) {
    let _ = window.with_webview(|wv| {
        use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Settings4;
        use windows_core::Interface;
        // SAFETY: COM calls on the live controller owned by this webview, on its UI thread.
        unsafe {
            let Ok(core) = wv.controller().CoreWebView2() else { return };
            let Ok(settings) = core.Settings() else { return };
            let _ = settings.SetIsStatusBarEnabled(false);
            if !cfg!(debug_assertions) {
                let _ = settings.SetAreDevToolsEnabled(false);
                let _ = settings.SetAreDefaultContextMenusEnabled(false);
            }
            if let Ok(s4) = settings.cast::<ICoreWebView2Settings4>() {
                let _ = s4.SetIsGeneralAutofillEnabled(false);
                let _ = s4.SetIsPasswordAutosaveEnabled(false);
            }
            if !cfg!(debug_assertions)
                && let Ok(s3) = settings.cast::<webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Settings3>()
            {
                let _ = s3.SetAreBrowserAcceleratorKeysEnabled(false);
            }
        }
    });
}

#[cfg(not(windows))]
pub fn harden_webview(_window: &tauri::WebviewWindow) {}
