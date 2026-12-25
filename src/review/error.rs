use thiserror::Error;

#[derive(Debug, Error)]
pub enum ReviewError {
    #[error("invalid review input: {0}")]
    InvalidInput(String),

    #[error("unsupported review hosting provider for remote `{0}`")]
    UnsupportedHost(String),

    #[error("{0} pull request review is not implemented yet")]
    UnsupportedProvider(String),

    #[error("missing access token for {provider} ({host}); configure it under Review -> GitHub -> API Key")]
    MissingToken { provider: String, host: String },

    #[error("authentication failed: {0}")]
    Unauthorized(String),

    #[error("review API HTTP {status}: {message}")]
    HttpStatus { status: u16, message: String },

    #[error("review API network error: {0}")]
    Network(String),

    #[error("failed to parse review API response: {0}")]
    Parse(String),

    #[error("credential store error: {0}")]
    SecretStore(#[from] crate::foundation::Error),
}

pub type ReviewResult<T> = std::result::Result<T, ReviewError>;
