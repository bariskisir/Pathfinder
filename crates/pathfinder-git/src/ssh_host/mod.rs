//! SSH server host key verification support for non-interactive Git over SSH.
//!
//! When system `git` runs non-interactively and OpenSSH rejects an unknown or changed
//! server host key (`Host key verification failed.`), this module detects the failure,
//! resolves the target host/port and `known_hosts` path, probes the server's public
//! host key, computes its SHA-256 fingerprint, and safely updates `known_hosts` only
//! after explicit user confirmation.

mod parse;
mod probe;

#[cfg(test)]
#[path = "../../tests/unit/ssh_host.rs"]
mod tests;

pub use parse::is_ssh_host_key_changed_stderr;
pub use parse::is_ssh_host_key_stderr;
pub use probe::accept_ssh_host_key;
pub use probe::probe_ssh_host_verification;

use crate::error::GitError;
use crate::repo::GitRepository;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Whether the SSH server host key is previously unknown or differs from `known_hosts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SshHostKeyStatus {
    /// Host is not present in the user's `known_hosts` file yet.
    Unknown,
    /// Host already exists in `known_hosts`, but the server presented a different key.
    Changed,
}

/// Verified details of an SSH server host key awaiting explicit user confirmation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SshHostVerificationPrompt {
    /// Whether the host is unknown or its fingerprint has changed.
    pub status: SshHostKeyStatus,
    /// Display target shown to the user (e.g. `github.com:22`).
    pub server_display: String,
    /// Canonical host token written to `known_hosts` (e.g. `github.com` or `[host]:2222`).
    pub known_hosts_entry_host: String,
    /// OpenSSH key algorithm name (e.g. `ssh-ed25519`, `ecdsa-sha2-nistp256`, `ssh-rsa`).
    pub key_type: String,
    /// Human-readable key type label (e.g. `Ed25519`, `ECDSA`, `RSA`).
    pub key_type_display: String,
    /// Base64-encoded public key material returned by the server.
    pub key_base64: String,
    /// SHA-256 fingerprint computed directly from `key_base64` (e.g. `SHA256:...`).
    pub fingerprint: String,
    /// Path to the `known_hosts` file that will be updated upon acceptance.
    pub known_hosts_path: PathBuf,
    /// Additional offending host/IP entries reported by OpenSSH stderr to clean up on change.
    pub offending_hosts: Vec<String>,
    /// Trimmed raw Git/SSH error output for diagnostics.
    pub details: String,
}

/// Source used to locate the SSH remote target after a host key verification failure.
#[derive(Debug, Clone)]
pub enum SshLookupTarget {
    /// Direct remote URL (e.g. clone, remote branch probe, remote connection test).
    Url(String),
    /// Existing local Git repository whose remote configuration provides the SSH URL.
    Repo {
        repo: GitRepository,
        remote: Option<String>,
        prefer_push_url: bool,
    },
}

/// Returns the stderr text when `err` is an SSH host key verification failure.
pub fn ssh_host_key_error_stderr(err: &GitError) -> Option<&str> {
    match err {
        GitError::CommandFailed { stderr, .. } if is_ssh_host_key_stderr(stderr) => {
            Some(stderr.as_str())
        }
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

/// Returns `true` when `err` is a Git subprocess failure caused by SSH host key verification.
pub fn is_ssh_host_key_error(err: &GitError) -> bool {
    ssh_host_key_error_stderr(err).is_some()
}
