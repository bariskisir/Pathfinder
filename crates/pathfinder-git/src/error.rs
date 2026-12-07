use thiserror::Error;

#[derive(Debug, Error)]
pub enum GitError {
    #[error("not a git repository: {0}")]
    NotARepository(String),

    #[error("git command failed (`{command}`, exit {exit_code:?}): {stderr}")]
    CommandFailed {
        command: String,
        exit_code: Option<i32>,
        stderr: String,
    },

    #[error("merge or rebase conflict detected: {0}")]
    ConflictDetected(String),

    #[error("invalid patch operation: {0}")]
    InvalidPatch(String),

    #[error("failed to parse git output: {0}")]
    ParseError(String),

    #[error("invalid argument: {0}")]
    InvalidInput(String),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("filesystem watcher error: {0}")]
    Watcher(#[from] notify::Error),

    #[error("git command timed out after {timeout_secs}s (`{command}`)")]
    TimedOut { command: String, timeout_secs: u64 },
}

/// Canonical crate error alias matching repository rules.
pub type Error = GitError;

/// Legacy-compatible result alias backed by [`GitError`].
pub type GitResult<T> = std::result::Result<T, GitError>;

/// Canonical crate result alias backed by [`Error`].
pub type Result<T> = std::result::Result<T, Error>;
