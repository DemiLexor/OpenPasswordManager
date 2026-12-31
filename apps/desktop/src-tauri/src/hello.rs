//! Unlock with Windows Hello (fingerprint, face or PIN).
//!
//! How it works:
//! * Enabling it (vault unlocked, master password typed again) creates a Windows
//!   Hello key credential `OpenPassword-<account>`. Its private key lives in the
//!   Windows Hello container (TPM-backed when the PC has a TPM) and can only be used
//!   after the user passes Windows Hello.
//! * A random 32-byte challenge is signed with that key. The signature is RSA
//!   PKCS#1 v1.5, which is deterministic, so the same challenge always gives the same
//!   signature; HKDF turns it into a 256-bit device key.
//! * The device key wraps the Account Key (`Session::seal_quick_unlock`); the wrap and
//!   the challenge are stored in `hello.json` next to the vault. Without a Windows
//!   Hello verification on this PC the file is useless: copying it (and the vault) to
//!   another computer gives nothing, and the master password is never stored.
//! * The master password is still required every [`MAX_DAYS`] days, after a key
//!   rotation, and whenever Windows Hello is unavailable.

use std::path::{Path, PathBuf};

use hkdf::Hkdf;
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use tauri::{AppHandle, State};
use uuid::Uuid;
use zeroize::Zeroizing;

use crate::{AppState, CmdResult, VaultState, err, keychain, now_unix, on_unlock_failed, on_unlocked};
use op_core::Error as CoreError;

const FILE: &str = "hello.json";
/// How long Windows Hello may be used before the master password is asked again.
pub const MAX_DAYS: i64 = 14;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct HelloFile {
    account: Uuid,
    #[serde(with = "b64")]
    challenge: Vec<u8>,
    #[serde(with = "b64")]
    blob: Vec<u8>,
    /// Last unlock with the master password. A usability policy (remember your
    /// password), not a security boundary: the blob still needs Windows Hello.
    password_at: i64,
}

mod b64 {
    use serde::{Deserialize, Deserializer, Serializer};
    pub fn serialize<S: Serializer>(v: &[u8], s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&data_encoding::BASE64.encode(v))
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<u8>, D::Error> {
        data_encoding::BASE64.decode(String::deserialize(d)?.as_bytes()).map_err(serde::de::Error::custom)
    }
}

fn path(dir: &Path) -> PathBuf {
    dir.join(FILE)
}

fn load(dir: &Path, account: &Uuid) -> Option<HelloFile> {
    let f: HelloFile = serde_json::from_slice(&std::fs::read(path(dir)).ok()?).ok()?;
    (f.account == *account).then_some(f)
}

fn save(dir: &Path, f: &HelloFile) -> Result<(), String> {
    let tmp = dir.join("hello.json.tmp");
    std::fs::write(&tmp, serde_json::to_vec(f).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, path(dir)).map_err(|e| e.to_string())
}

fn remove(dir: &Path) {
    let _ = std::fs::remove_file(path(dir));
}

/// Records an unlock with the master password (restarts the [`MAX_DAYS`] window).
pub fn password_used(dir: &Path, account: &Uuid) {
    if let Some(mut f) = load(dir, account) {
        f.password_at = now_unix();
        let _ = save(dir, &f);
    }
}

/// Forgets Windows Hello unlock (after a key rotation the wrap is useless anyway).
pub fn reset(dir: &Path, account: &Uuid) {
    remove(dir);
    platform::delete(account);
}

fn device_key(signature: &[u8], challenge: &[u8]) -> Zeroizing<[u8; 32]> {
    let mut out = Zeroizing::new([0u8; 32]);
    Hkdf::<Sha256>::new(Some(challenge), signature)
        .expand(b"openpassword/v1/windows-hello", &mut out[..])
        .expect("32 bytes is a valid HKDF length");
    out
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HelloStatus {
    /// Windows Hello is set up on this PC.
    available: bool,
    /// Unlock with Windows Hello is turned on for this vault.
    enabled: bool,
    /// The master password is due (Windows Hello is temporarily not offered).
    password_due: bool,
    max_days: i64,
}

fn account_of(state: &AppState) -> Option<Uuid> {
    match &state.lock().state {
        VaultState::Locked(f) => Some(f.account_id()),
        VaultState::Unlocked(s) => Some(s.account_id()),
        _ => None,
    }
}

#[tauri::command]
pub async fn hello_status(state: State<'_, AppState>) -> CmdResult<HelloStatus> {
    let st = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let file = account_of(&st).and_then(|a| load(&st.data_dir, &a));
        let password_due = file.as_ref().is_some_and(|f| now_unix() - f.password_at > MAX_DAYS * 86_400);
        Ok(HelloStatus { available: platform::available(), enabled: file.is_some(), password_due, max_days: MAX_DAYS })
    })
    .await
    .map_err(|e| err("internal", e.to_string()))?
}

/// Turns Windows Hello unlock on. Requires the master password again and a Windows
/// Hello verification (the system dialog appears).
#[tauri::command]
pub async fn hello_enable(state: State<'_, AppState>, master_password: String) -> CmdResult<()> {
    let master_password = Zeroizing::new(master_password);
    let st = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let account = {
            let g = st.lock();
            let VaultState::Unlocked(s) = &g.state else { return Err(err("locked", "vault is locked")) };
            let sk = keychain::load(&s.account_id()).ok_or_else(|| err("secret_key_required", "secret key required"))?;
            s.verify_credentials(&master_password, &sk)?;
            s.account_id()
        };
        // The Windows Hello dialog may take a while: never hold the state lock here.
        let challenge: [u8; 32] = op_core::crypto::random_array()?;
        let signature = Zeroizing::new(platform::enroll_and_sign(&account, &challenge)?);
        let key = device_key(&signature, &challenge);
        let g = st.lock();
        let VaultState::Unlocked(s) = &g.state else { return Err(err("locked", "vault is locked")) };
        let blob = s.seal_quick_unlock(&key)?;
        save(&st.data_dir, &HelloFile { account, challenge: challenge.to_vec(), blob, password_at: now_unix() })
            .map_err(|e| err("io", e))
    })
    .await
    .map_err(|e| err("internal", e.to_string()))?
}

#[tauri::command]
pub fn hello_disable(state: State<'_, AppState>) -> CmdResult<()> {
    let account = account_of(&state).ok_or_else(|| err("not_found", "no vault"))?;
    reset(&state.data_dir, &account);
    Ok(())
}

#[tauri::command]
pub async fn unlock_hello(app: AppHandle, state: State<'_, AppState>) -> CmdResult<()> {
    let st = state.inner().clone();
    let account = {
        let g = st.lock();
        if let Some(wait) = g.retry_after.and_then(|t| t.checked_duration_since(std::time::Instant::now())) {
            return Err(err("throttled", (wait.as_secs() + 1).to_string()));
        }
        match &g.state {
            VaultState::Locked(f) => f.account_id(),
            _ => return Err(err("not_locked", "vault is not locked")),
        }
    };
    let file = load(&st.data_dir, &account).ok_or_else(|| err("hello_off", "windows hello is not enabled"))?;
    if now_unix() - file.password_at > MAX_DAYS * 86_400 {
        return Err(err("hello_password_due", "master password required"));
    }
    let challenge = file.challenge.clone();
    let signature = tauri::async_runtime::spawn_blocking(move || platform::sign(&account, &challenge))
        .await
        .map_err(|e| err("internal", e.to_string()))??;
    let key = device_key(&signature, &file.challenge);

    let vault = {
        let mut g = st.lock();
        match std::mem::replace(&mut g.state, VaultState::Busy) {
            VaultState::Locked(f) if f.account_id() == account => f,
            other => {
                g.state = other;
                return Err(err("not_locked", "vault is not locked"));
            }
        }
    };
    let res = vault.unlock_quick(&key, &file.blob, i64::MAX);
    let mut g = st.lock();
    match res {
        Ok(session) => {
            on_unlocked(&app, &st, &mut g, session);
            Ok(())
        }
        Err(e) => {
            // The wrap no longer matches (keys rotated on another device, file
            // replaced…): forget it so the user is not asked again for nothing.
            if matches!(e, CoreError::InvalidCredentials) {
                reset(&st.data_dir, &account);
            }
            let _ = on_unlock_failed(&st, &mut g, CoreError::Integrity);
            Err(err("hello_invalid", "windows hello unlock is no longer valid"))
        }
    }
}

#[cfg(windows)]
mod platform {
    use uuid::Uuid;
    use windows::Security::Credentials::{
        KeyCredential, KeyCredentialCreationOption, KeyCredentialManager, KeyCredentialStatus,
    };
    use windows::Security::Cryptography::CryptographicBuffer;
    use windows::core::HSTRING;

    use crate::{CmdError, err};

    fn name(account: &Uuid) -> HSTRING {
        HSTRING::from(format!("OpenPassword-{account}"))
    }

    fn status_error(s: KeyCredentialStatus) -> CmdError {
        match s {
            KeyCredentialStatus::UserCanceled => err("hello_canceled", "canceled"),
            KeyCredentialStatus::NotFound => err("hello_invalid", "credential not found"),
            KeyCredentialStatus::UserPrefersPassword => err("hello_canceled", "user prefers password"),
            KeyCredentialStatus::SecurityDeviceLocked => err("hello_locked", "security device locked"),
            _ => err("hello_failed", format!("windows hello status {}", s.0)),
        }
    }

    fn win(e: windows::core::Error) -> CmdError {
        err("hello_failed", e.message().to_string())
    }

    pub fn available() -> bool {
        KeyCredentialManager::IsSupportedAsync().and_then(|op| op.join()).unwrap_or(false)
    }

    /// The Windows Hello dialog of a desktop app often opens behind its window: bring
    /// it to the front while we wait.
    fn raise_dialog() {
        std::thread::spawn(|| {
            use windows_sys::Win32::UI::WindowsAndMessaging::{FindWindowW, SetForegroundWindow};
            let class: Vec<u16> = "Credential Dialog Xaml Host\0".encode_utf16().collect();
            for _ in 0..40 {
                std::thread::sleep(std::time::Duration::from_millis(100));
                // SAFETY: null-terminated UTF-16 string; the handle is only passed back to Win32.
                let hwnd = unsafe { FindWindowW(class.as_ptr(), std::ptr::null()) };
                if !hwnd.is_null() {
                    // SAFETY: plain Win32 call on a window handle returned above.
                    unsafe { SetForegroundWindow(hwnd) };
                    return;
                }
            }
        });
    }

    fn sign_with(cred: &KeyCredential, challenge: &[u8]) -> Result<Vec<u8>, CmdError> {
        let data = CryptographicBuffer::CreateFromByteArray(challenge).map_err(win)?;
        raise_dialog();
        let res = cred.RequestSignAsync(&data).map_err(win)?.join().map_err(win)?;
        let status = res.Status().map_err(win)?;
        if status != KeyCredentialStatus::Success {
            return Err(status_error(status));
        }
        let mut out = windows::core::Array::<u8>::new();
        CryptographicBuffer::CopyToByteArray(&res.Result().map_err(win)?, &mut out).map_err(win)?;
        Ok(out.to_vec())
    }

    pub fn enroll_and_sign(account: &Uuid, challenge: &[u8]) -> Result<Vec<u8>, CmdError> {
        if !available() {
            return Err(err("hello_unavailable", "windows hello is not set up"));
        }
        raise_dialog();
        let res = KeyCredentialManager::RequestCreateAsync(&name(account), KeyCredentialCreationOption::ReplaceExisting)
            .map_err(win)?
            .join()
            .map_err(win)?;
        let status = res.Status().map_err(win)?;
        if status != KeyCredentialStatus::Success {
            return Err(status_error(status));
        }
        sign_with(&res.Credential().map_err(win)?, challenge)
    }

    pub fn sign(account: &Uuid, challenge: &[u8]) -> Result<Vec<u8>, CmdError> {
        let res = KeyCredentialManager::OpenAsync(&name(account)).map_err(win)?.join().map_err(win)?;
        let status = res.Status().map_err(win)?;
        if status != KeyCredentialStatus::Success {
            return Err(status_error(status));
        }
        sign_with(&res.Credential().map_err(win)?, challenge)
    }

    pub fn delete(account: &Uuid) {
        if let Ok(op) = KeyCredentialManager::DeleteAsync(&name(account)) {
            let _ = op.join();
        }
    }
}

#[cfg(not(windows))]
mod platform {
    use uuid::Uuid;

    use crate::{CmdError, err};

    pub fn available() -> bool {
        false
    }
    pub fn enroll_and_sign(_: &Uuid, _: &[u8]) -> Result<Vec<u8>, CmdError> {
        Err(err("hello_unavailable", "not supported on this platform"))
    }
    pub fn sign(_: &Uuid, _: &[u8]) -> Result<Vec<u8>, CmdError> {
        Err(err("hello_unavailable", "not supported on this platform"))
    }
    pub fn delete(_: &Uuid) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn device_key_is_deterministic_and_bound_to_the_challenge() {
        assert_eq!(*device_key(b"sig", b"c1"), *device_key(b"sig", b"c1"));
        assert_ne!(*device_key(b"sig", b"c1"), *device_key(b"sig", b"c2"));
        assert_ne!(*device_key(b"sig", b"c1"), *device_key(b"sig2", b"c1"));
    }

    #[test]
    fn hello_file_is_per_account() {
        let dir = tempfile::tempdir().unwrap();
        let a = Uuid::new_v4();
        save(dir.path(), &HelloFile { account: a, challenge: vec![1; 32], blob: vec![2; 10], password_at: 5 }).unwrap();
        assert!(load(dir.path(), &a).is_some());
        assert!(load(dir.path(), &Uuid::new_v4()).is_none());
        password_used(dir.path(), &a);
        assert!(load(dir.path(), &a).unwrap().password_at > 5);
    }
}
