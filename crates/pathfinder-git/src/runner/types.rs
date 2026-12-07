use crate::error::GitResult;
use crate::runner::OutputLog;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct GitCommandSpec {
    pub cwd: PathBuf,
    pub args: Vec<String>,
    pub stdin: Option<Vec<u8>>,
    pub env: Vec<(String, String)>,
    pub record_output: bool,
}

impl GitCommandSpec {
    pub fn new<I, S>(cwd: impl Into<PathBuf>, args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        Self {
            cwd: cwd.into(),
            args: args.into_iter().map(Into::into).collect(),
            stdin: None,
            env: Vec::new(),
            record_output: true,
        }
    }

    pub fn with_stdin(mut self, data: impl Into<Vec<u8>>) -> Self {
        self.stdin = Some(data.into());
        self
    }

    pub fn with_env(mut self, key: impl Into<String>, val: impl Into<String>) -> Self {
        self.env.push((key.into(), val.into()));
        self
    }

    pub fn silent(mut self) -> Self {
        self.record_output = false;
        self
    }
}

#[derive(Debug, Clone)]
pub struct GitCommandOutput {
    pub exit_code: Option<i32>,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    pub duration_ms: u64,
    pub success: bool,
}

impl GitCommandOutput {
    pub fn stdout_lossy(&self) -> String {
        String::from_utf8_lossy(&self.stdout).into_owned()
    }

    pub fn stderr_lossy(&self) -> String {
        String::from_utf8_lossy(&self.stderr).into_owned()
    }
}

/// Startup probe result reporting whether a usable system Git executable exists.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GitInstallationStatus {
    Available {
        executable: PathBuf,
        version: String,
    },
    Missing {
        configured: Option<PathBuf>,
        searched: Vec<PathBuf>,
        install_hint: String,
    },
}

impl GitInstallationStatus {
    pub fn is_available(&self) -> bool {
        matches!(self, Self::Available { .. })
    }

    pub fn version_display(&self) -> String {
        match self {
            Self::Available { version, .. } => version.clone(),
            Self::Missing { .. } => "git (not found)".to_string(),
        }
    }
}

/// Dependency-inversion boundary for executing Git CLI commands.
///
/// # Contract
/// - Implementations must be thread-safe (`Send + Sync`) and safe to share across worker tasks.
/// - Commands must run non-interactively (`GIT_TERMINAL_PROMPT=0`) with UTF-8 unquoted output.
/// - `run_raw` returns [`Ok`] even on non-zero exit codes; `run` maps non-zero exits to
///   [`GitError::ConflictDetected`](crate::GitError::ConflictDetected) or
///   [`GitError::CommandFailed`](crate::GitError::CommandFailed) with secrets redacted.
/// - Commands with `spec.record_output == true` must be recorded in [`Self::output_log`].
pub trait CommandRunner: Send + Sync {
    /// Executes `spec` and returns the captured exit status and streams without interpreting exit status as an error.
    fn run_raw(&self, spec: &GitCommandSpec) -> GitResult<GitCommandOutput>;
    /// Executes `spec` and returns an error when Git exits with a non-zero status.
    fn run(&self, spec: &GitCommandSpec) -> GitResult<GitCommandOutput>;
    /// Returns the resolved path to the `git` executable.
    fn git_executable(&self) -> &Path;
    /// Returns the shared bounded output ring buffer for recorded commands.
    fn output_log(&self) -> &OutputLog;
}

pub(super) fn format_command_display(args: &[String]) -> String {
    let mut parts = Vec::with_capacity(args.len() + 1);
    parts.push("git".to_string());
    for a in args {
        let safe = super::redact::redact_git_arg(a);
        if safe.contains(' ') || safe.is_empty() {
            parts.push(format!("\"{}\"", safe.replace('"', "\\\"")));
        } else {
            parts.push(safe);
        }
    }
    parts.join(" ")
}
