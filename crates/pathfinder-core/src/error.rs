//! Shared error type and `Result` alias for `pathfinder-core`.

use thiserror::Error;

/// Errors returned by configuration, serialization, localization, and launcher helpers.
#[derive(Debug, Error)]
pub enum Error {
    /// Filesystem or OS process spawning failure.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    /// JSON serialization or deserialization failure.
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    /// Invalid user-supplied input or unsupported URI scheme.
    #[error("invalid input: {0}")]
    InvalidInput(String),

    /// OS credential / secret store operation failure.
    #[error("secret store error: {0}")]
    SecretStore(String),
}

/// Crate-wide result alias backed by [`Error`].
pub type Result<T> = std::result::Result<T, Error>;
