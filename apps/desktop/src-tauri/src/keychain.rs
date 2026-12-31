//! Stores the Secret Key in the OS credential store (Windows Credential Manager,
//! macOS Keychain, Secret Service on Linux), protected by the user's OS login.
//!
//! On Windows the credential is written with **Local** persistence. The library
//! default is *Enterprise*, which roams the credential with the user's domain
//! profile to other machines and domain servers: together with a roamed vault file
//! that would put both secrets in the hands of whoever controls the domain.

use std::collections::HashMap;

use op_core::SecretKey;
use uuid::Uuid;
use zeroize::Zeroizing;

const SERVICE: &str = "OpenPassword";

fn entry(account: &Uuid) -> Result<keyring_core::Entry, String> {
    // Initialises the platform default store (once).
    keyring::Entry::store_status().as_ref().map_err(|e| e.to_string())?;
    let user = format!("secret-key:{account}");
    let mods: HashMap<&str, &str> =
        if cfg!(windows) { HashMap::from([("persistence", "Local")]) } else { HashMap::new() };
    if mods.is_empty() {
        keyring_core::Entry::new(SERVICE, &user)
    } else {
        keyring_core::Entry::new_with_modifiers(SERVICE, &user, &mods)
    }
    .map_err(|e| e.to_string())
}

pub fn store(account: &Uuid, sk: &SecretKey) -> Result<(), String> {
    let e = entry(account)?;
    // Persistence only applies when a credential is created, so replace any older one.
    let _ = e.delete_credential();
    e.set_password(&sk.display()).map_err(|e| e.to_string())
}

pub fn load(account: &Uuid) -> Option<SecretKey> {
    let text = Zeroizing::new(entry(account).ok()?.get_password().ok()?);
    SecretKey::parse(&text).ok()
}

pub fn delete(account: &Uuid) -> Result<(), String> {
    match entry(account)?.delete_credential() {
        Ok(()) | Err(keyring_core::Error::NoEntry) => Ok(()),
        Err(e) => Err(e.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Uses the real OS credential store with a throwaway account id.
    #[test]
    fn store_load_delete_roundtrip() {
        let account = Uuid::new_v4();
        let sk = SecretKey::generate().unwrap();
        store(&account, &sk).unwrap();
        assert_eq!(load(&account).unwrap().as_bytes(), sk.as_bytes());
        #[cfg(windows)]
        {
            let attrs = entry(&account).unwrap().get_attributes().unwrap();
            assert_eq!(attrs.get("persistence").map(|s| s.to_lowercase()).as_deref(), Some("local"), "must not roam");
        }
        delete(&account).unwrap();
        assert!(load(&account).is_none());
        delete(&account).unwrap(); // idempotent
    }
}
