use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    /// Wrong master password or Secret Key. Deliberately does not say which.
    #[error("invalid master password or secret key")]
    InvalidCredentials,

    /// Ciphertext failed authentication: the data was tampered with or corrupted.
    #[error("data integrity check failed")]
    Integrity,

    #[error("invalid secret key format")]
    InvalidSecretKey,

    #[error("invalid TOTP secret: {0}")]
    InvalidTotp(String),

    #[error("invalid parameters: {0}")]
    InvalidParams(String),

    #[error("not found: {0}")]
    NotFound(String),

    #[error("vault file already exists")]
    AlreadyExists,

    #[error("unsupported vault format version {0}")]
    UnsupportedVersion(u32),

    #[error("operating system random generator failed")]
    Rng,

    #[error("database error: {0}")]
    Db(#[from] rusqlite::Error),

    #[error("serialization error: {0}")]
    Serde(#[from] serde_json::Error),
}

pub type Result<T> = std::result::Result<T, Error>;
