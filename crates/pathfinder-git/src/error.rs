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
}

pub type GitResult<T> = Result<T, GitError>;
