//! App settings.
//!
//! Security-relevant settings live **encrypted inside the vault** (see
//! `Session::settings_blob`), so nobody can weaken auto-lock or clipboard clearing by
//! editing a file. Only the UI language (needed before unlocking) is kept in a plain
//! `settings.json`; if the encrypted copy is missing, secure defaults are used.

use std::path::Path;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    /// 0 = never.
    pub auto_lock_minutes: u32,
    /// 0 = never clear.
    pub clipboard_clear_seconds: u32,
    pub language: String,
    /// "system" | "light" | "dark". UI-only, kept next to the language.
    pub appearance: String,
    pub travel_mode: bool,
    /// Hide the window from screenshots / screen sharing (Windows display affinity).
    pub screen_protection: bool,
    pub lock_on_minimize: bool,
    /// Lock when Windows locks (Win+L, sleep, user switch).
    pub lock_on_system_lock: bool,
    /// Daily encrypted snapshot of the vault on unlock (last 10 kept).
    pub auto_backup: bool,
    /// Show website icons for logins (fetched from the site itself, cached encrypted).
    pub site_icons: bool,
    /// Sync with this account's other devices on the local network.
    pub lan_sync: bool,
    /// Extra folder (USB drive, NAS, external disk…) that also receives the encrypted
    /// automatic backups, so a dead disk does not take the backups with it. Empty = off.
    pub backup_mirror: String,
    /// Run the Watchtower online checks on unlock when the last one is older than a day.
    pub breach_auto_check: bool,
    /// Include e-mail exposure lookups (sends the e-mail addresses to XposedOrNot).
    pub breach_emails: bool,
    /// Local profile shown in Settings and printed on the Emergency Kit.
    pub profile_name: String,
    pub profile_email: String,
    /// `data:image/...` URL, small.
    pub profile_avatar: String,
    /// Browser extension bridge (Native Messaging host registered + local listener).
    /// Also kept in the plain UI prefs so the bridge can answer "locked" before unlock.
    pub browser_integration: bool,
    /// SSH agent on the `openssh-ssh-agent` named pipe (keys stay in the vault).
    /// Kept in the plain UI prefs so it can start (and ask to unlock) before unlock.
    pub ssh_agent: bool,
    /// `opw` command-line tool access (named pipe, each terminal approved in the app).
    pub cli_integration: bool,
    /// Minutes an approval of a terminal (CLI or SSH) lasts. 0 = ask every time.
    pub dev_approval_minutes: u32,
}

const MAX_AVATAR: usize = 300 * 1024;

impl Default for Settings {
    fn default() -> Self {
        Settings {
            auto_lock_minutes: 5,
            clipboard_clear_seconds: 30,
            language: "es".into(),
            appearance: "system".into(),
            travel_mode: false,
            screen_protection: false,
            lock_on_minimize: false,
            lock_on_system_lock: true,
            auto_backup: true,
            site_icons: true,
            lan_sync: false,
            backup_mirror: String::new(),
            breach_auto_check: false,
            breach_emails: false,
            profile_name: String::new(),
            profile_email: String::new(),
            profile_avatar: String::new(),
            browser_integration: false,
            ssh_agent: false,
            cli_integration: false,
            dev_approval_minutes: 10,
        }
    }
}

#[derive(Serialize, Deserialize, Default)]
struct UiPrefs {
    #[serde(default)]
    language: String,
    #[serde(default)]
    appearance: String,
    #[serde(default)]
    browser_integration: bool,
    #[serde(default)]
    ssh_agent: bool,
    #[serde(default)]
    cli_integration: bool,
}

impl Settings {
    /// Every folder that receives automatic backups.
    pub fn backup_dirs(&self, local: &Path) -> Vec<std::path::PathBuf> {
        let mut v = vec![local.to_path_buf()];
        if !self.backup_mirror.is_empty() {
            v.push(Path::new(&self.backup_mirror).join("OpenPassword backups"));
        }
        v
    }

    /// Settings before unlock: secure defaults + the UI language from disk.
    pub fn load_prelock(path: &Path) -> Settings {
        let prefs = std::fs::read(path).ok().and_then(|b| serde_json::from_slice::<UiPrefs>(&b).ok()).unwrap_or_default();
        Settings { language: prefs.language, appearance: prefs.appearance, browser_integration: prefs.browser_integration, ssh_agent: prefs.ssh_agent, cli_integration: prefs.cli_integration, ..Default::default() }.sanitized()
    }

    /// Persists the UI-only preferences (language, appearance) needed before unlock.
    pub fn save_ui_prefs(&self, path: &Path) -> Result<(), String> {
        let prefs = UiPrefs { language: self.language.clone(), appearance: self.appearance.clone(), browser_integration: self.browser_integration, ssh_agent: self.ssh_agent, cli_integration: self.cli_integration };
        let json = serde_json::to_vec_pretty(&prefs).map_err(|e| e.to_string())?;
        std::fs::write(path, json).map_err(|e| e.to_string())
    }

    pub fn from_vault(blob: &[u8], ui: &Settings) -> Option<Settings> {
        let mut s: Settings = serde_json::from_slice(blob).ok()?;
        s.language = ui.language.clone();
        s.appearance = ui.appearance.clone();
        s.browser_integration = ui.browser_integration;
        s.ssh_agent = ui.ssh_agent;
        s.cli_integration = ui.cli_integration;
        Some(s.sanitized())
    }

    pub fn to_vault(&self) -> Vec<u8> {
        serde_json::to_vec(self).unwrap_or_default()
    }

    pub fn sanitized(mut self) -> Settings {
        self.auto_lock_minutes = self.auto_lock_minutes.min(240);
        self.clipboard_clear_seconds = self.clipboard_clear_seconds.min(600);
        self.dev_approval_minutes = self.dev_approval_minutes.min(480);
        if self.language != "en" {
            self.language = "es".into();
        }
        if !matches!(self.appearance.as_str(), "light" | "dark") {
            self.appearance = "system".into();
        }
        if !self.backup_mirror.is_empty() && !Path::new(&self.backup_mirror).is_absolute() {
            self.backup_mirror.clear();
        }
        self.profile_name = self.profile_name.trim().chars().filter(|c| !c.is_control()).take(64).collect();
        self.profile_email = self.profile_email.trim().chars().filter(|c| !c.is_control()).take(254).collect();
        let image = ["data:image/png;base64,", "data:image/jpeg;base64,", "data:image/webp;base64,"];
        if self.profile_avatar.len() > MAX_AVATAR || !image.iter().any(|p| self.profile_avatar.starts_with(p))
            || !self.profile_avatar.bytes().all(|b| b.is_ascii_alphanumeric() || b"+/=:;,-".contains(&b)) {
            self.profile_avatar.clear();
        }
        self
    }
}
