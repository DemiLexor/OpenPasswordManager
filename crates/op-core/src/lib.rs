//! OpenPassword core: cryptography, encrypted local storage and password utilities.
//!
//! This crate is UI-agnostic and is shared by the desktop app, the future mobile app,
//! the CLI and the optional self-hosted sync server.

pub mod attachments;
pub mod autofill;
pub mod breach;
pub mod crypto;
pub mod error;
pub mod export;
pub mod generator;
pub mod groups;
pub mod import;
pub mod model;
pub mod recovery;
pub mod rotate;
pub mod secret_key;
pub mod secure_export;
pub mod sharing;
pub mod sites;
pub mod ssh;
pub mod store;
pub mod sync;
pub mod totp;
pub mod travel;
pub mod watchtower;
pub mod webauthn;

pub use error::{Error, Result};
pub use secret_key::SecretKey;
pub use store::{Session, VaultFile};

/// Current Unix time in seconds.
pub fn now_unix() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}
