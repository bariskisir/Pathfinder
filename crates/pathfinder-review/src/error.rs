//! Error types and canonical result aliases for `pathfinder-review`.

use thiserror::Error;

/// Errors returned by integrated GitHub and GitLab review operations.
#[derive(Debug, Error)]
pub enum ReviewError {
    /// Missing or malformed caller input.
    #[error("invalid review input: {0}")]
    InvalidInput(String),

    /// Remote URL does not point to a supported GitHub or GitLab host.
    #[error("unsupported review hosting provider for remote `{0}`")]
    UnsupportedHost(String),

    /// No personal access token is saved in the OS keychain for this provider/host.
    #[error("missing access token for {provider} ({host}); configure it under Review -> Configure")]
    MissingToken { provider: String, host: String },

    /// HTTP 401/403 authentication or permission rejection.
    #[error("authentication failed: {0}")]
    Unauthorized(String),

    /// Non-success HTTP response from the review provider API.
    #[error("review API HTTP {status}: {message}")]
    HttpStatus { status: u16, message: String },

    /// Underlying HTTP transport or connection failure.
    #[error("review API network error: {0}")]
    Network(String),

    /// Response payload did not match expected JSON schema.
    #[error("failed to parse review API response: {0}")]
    Parse(String),

    /// OS credential store error propagated from `pathfinder-core`.
    #[error("credential store error: {0}")]
    SecretStore(#[from] pathfinder_core::Error),
}

/// Canonical crate error alias.
pub type Error = ReviewError;

/// Canonical crate result alias backed by [`ReviewError`].
pub type ReviewResult<T> = std::result::Result<T, ReviewError>;

/// Canonical short result alias backed by [`Error`].
pub type Result<T> = ReviewResult<T>;
