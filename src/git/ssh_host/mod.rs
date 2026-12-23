mod parse;
mod probe;

#[cfg(test)]
#[path = "../../../tests/git/unit/ssh_host.rs"]
mod tests;

pub use parse::is_ssh_host_key_changed_stderr;
pub use parse::is_ssh_host_key_stderr;
pub use probe::accept_ssh_host_key;
pub use probe::probe_ssh_host_verification;

use crate::git::error::GitError;
use crate::git::repo::GitRepository;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SshHostKeyStatus {
    Unknown,

    Changed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SshHostVerificationPrompt {
    pub status: SshHostKeyStatus,

    pub server_display: String,

    pub known_hosts_entry_host: String,

    pub key_type: String,

    pub key_type_display: String,

    pub key_base64: String,

    pub fingerprint: String,

    pub known_hosts_path: PathBuf,

    pub offending_hosts: Vec<String>,

    pub details: String,
}

#[derive(Debug, Clone)]
pub enum SshLookupTarget {
    Url(String),

    Repo { repo: GitRepository, remote: Option<String>, prefer_push_url: bool },
}

pub fn ssh_host_key_error_stderr(err: &GitError) -> Option<&str> {
    match err {
        GitError::CommandFailed { stderr, .. } if is_ssh_host_key_stderr(stderr) => Some(stderr.as_str()),
        GitError::CommandFailed { .. }
        | GitError::NotARepository(_)
        | GitError::ConflictDetected(_)
        | GitError::InvalidPatch(_)
        | GitError::ParseError(_)
        | GitError::InvalidInput(_)
        | GitError::Io(_)
        | GitError::Watcher(_)
        | GitError::TimedOut { .. } => None,
    }
}

pub fn is_ssh_host_key_error(err: &GitError) -> bool {
    ssh_host_key_error_stderr(err).is_some()
}
