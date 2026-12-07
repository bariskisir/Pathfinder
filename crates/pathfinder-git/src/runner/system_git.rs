//! Bounded, non-interactive system `git` CLI executor with credential redaction,
//! concurrency permit limiting, subprocess timeouts, and `OutputLog` recording.

use super::CommandRunner;
use super::GitCommandOutput;
use super::GitCommandSpec;
use super::GitInstallationStatus;
use super::OutputLog;
use super::redact::redact_text_secrets;
use super::types::format_command_display;
use crate::error::GitError;
use crate::error::GitResult;
use parking_lot::Condvar;
use parking_lot::Mutex;
use std::io::Read;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;
use std::time::Instant;

const DEFAULT_MAX_CONCURRENT_GIT: usize = 8;
const DEFAULT_COMMAND_TIMEOUT_SECS: u64 = 120;

#[derive(Debug)]
struct ConcurrencyLimiter {
    active: Mutex<usize>,
    cvar: Condvar,
    max: usize,
}

impl ConcurrencyLimiter {
    fn new(max: usize) -> Self {
        Self {
            active: Mutex::new(0),
            cvar: Condvar::new(),
            max: max.max(1),
        }
    }

    fn acquire(self: &Arc<Self>) -> PermitGuard {
        let mut active = self.active.lock();
        while *active >= self.max {
            self.cvar.wait(&mut active);
        }
        *active += 1;
        PermitGuard {
            limiter: Arc::clone(self),
        }
    }
}

struct PermitGuard {
    limiter: Arc<ConcurrencyLimiter>,
}

impl Drop for PermitGuard {
    fn drop(&mut self) {
        let mut active = self.limiter.active.lock();
        *active = active.saturating_sub(1);
        self.limiter.cvar.notify_one();
    }
}

/// Executes system Git CLI commands cross-platform (Windows, macOS, Linux) with
/// UTF-8/unquoted-path safety, non-interactive prompt guards, hidden Windows consoles,
/// bounded concurrency, subprocess timeout enforcement, and redacted `OutputLog` tracking.
#[derive(Debug, Clone)]
pub struct SystemGitRunner {
    pub(super) git_executable: PathBuf,
    pub(super) explicit_override: bool,
    pub(super) output_log: OutputLog,
    limiter: Arc<ConcurrencyLimiter>,
    command_timeout: Duration,
}

impl Default for SystemGitRunner {
    fn default() -> Self {
        Self::new(None, OutputLog::new())
    }
}

impl SystemGitRunner {
    /// Creates a new Git CLI runner bound to `output_log` with default concurrency and timeout bounds.
    pub fn new(git_executable: Option<PathBuf>, output_log: OutputLog) -> Self {
        let explicit_override = git_executable.is_some();
        Self {
            git_executable: git_executable.unwrap_or_else(|| PathBuf::from("git")),
            explicit_override,
            output_log,
            limiter: Arc::new(ConcurrencyLimiter::new(DEFAULT_MAX_CONCURRENT_GIT)),
            command_timeout: Duration::from_secs(DEFAULT_COMMAND_TIMEOUT_SECS),
        }
    }

    /// Overrides the per-command timeout enforced on spawned `git` subprocesses.
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.command_timeout = timeout;
        self
    }

    /// Probes the configured or system Git executable and returns both a ready runner
    /// (pointing at the discovered binary if found) and the installation status.
    pub fn discover(
        configured: Option<PathBuf>,
        output_log: OutputLog,
    ) -> (Self, GitInstallationStatus) {
        let runner = Self::new(configured.clone(), output_log.clone());
        let status = runner.probe_installation();
        match &status {
            GitInstallationStatus::Available { executable, .. } => (
                Self {
                    git_executable: executable.clone(),
                    explicit_override: configured.is_some(),
                    output_log,
                    limiter: runner.limiter,
                    command_timeout: runner.command_timeout,
                },
                status,
            ),
            GitInstallationStatus::Missing { .. } => (runner, status),
        }
    }

    /// Returns the resolved path of the `git` executable.
    pub fn git_executable(&self) -> &Path {
        &self.git_executable
    }

    /// Returns the shared ring buffer of recorded Git commands.
    pub fn output_log(&self) -> &OutputLog {
        &self.output_log
    }

    /// Executes a command and returns raw output without converting non-zero exit codes into `Err`.
    #[tracing::instrument(name = "git.run_raw", level = "debug", skip_all)]
    pub fn run_raw(&self, spec: &GitCommandSpec) -> GitResult<GitCommandOutput> {
        let _permit = self.limiter.acquire();
        let start = Instant::now();
        let cmd_display = format_command_display(&spec.args);

        let mut cmd = Command::new(&self.git_executable);
        cmd.current_dir(&spec.cwd)
            .arg("-c")
            .arg("core.quotepath=false")
            .arg("-c")
            .arg("i18n.logOutputEncoding=UTF-8")
            .arg("-c")
            .arg("color.ui=false")
            .args(&spec.args)
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("LC_ALL", "C")
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        if spec.stdin.is_some() {
            cmd.stdin(Stdio::piped());
        } else {
            cmd.stdin(Stdio::null());
        }

        for (k, v) in &spec.env {
            cmd.env(k, v);
        }

        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }

        let mut child = cmd.spawn()?;
        let stdout_pipe = child.stdout.take();
        let stderr_pipe = child.stderr.take();
        let stdin_pipe = child.stdin.take();
        let timeout = self.command_timeout;

        let (status, stdout_bytes, stderr_bytes, timed_out) = std::thread::scope(|s| {
            let stdin_handle = spec.stdin.as_deref().map(|bytes| {
                s.spawn(move || {
                    if let Some(mut pipe) = stdin_pipe {
                        let _ = pipe.write_all(bytes);
                    }
                })
            });
            let stdout_handle = s.spawn(move || {
                let mut buf = Vec::new();
                if let Some(mut pipe) = stdout_pipe {
                    let _ = pipe.read_to_end(&mut buf);
                }
                buf
            });
            let stderr_handle = s.spawn(move || {
                let mut buf = Vec::new();
                if let Some(mut pipe) = stderr_pipe {
                    let _ = pipe.read_to_end(&mut buf);
                }
                buf
            });

            let mut exited = None;
            let mut timed_out = false;
            loop {
                match child.try_wait() {
                    Ok(Some(st)) => {
                        exited = Some(st);
                        break;
                    }
                    Ok(None) => {
                        if start.elapsed() >= timeout {
                            let _ = child.kill();
                            let _ = child.wait();
                            timed_out = true;
                            break;
                        }
                        std::thread::sleep(Duration::from_millis(5));
                    }
                    Err(err) => return Err(GitError::Io(err)),
                }
            }

            if let Some(h) = stdin_handle {
                let _ = h.join();
            }
            let out_bytes = stdout_handle.join().unwrap_or_default();
            let err_bytes = stderr_handle.join().unwrap_or_default();
            Ok((exited, out_bytes, err_bytes, timed_out))
        })?;

        let duration_ms = start.elapsed().as_millis() as u64;
        if timed_out {
            tracing::warn!(
                cmd = %cmd_display,
                timeout_secs = timeout.as_secs(),
                "git command timed out"
            );
            return Err(GitError::TimedOut {
                command: cmd_display,
                timeout_secs: timeout.as_secs(),
            });
        }

        let success = status.is_some_and(|s| s.success());
        let exit_code = status.and_then(|s| s.code());

        if spec.record_output {
            let safe_stdout = redact_text_secrets(&String::from_utf8_lossy(&stdout_bytes));
            let safe_stderr = redact_text_secrets(&String::from_utf8_lossy(&stderr_bytes));
            self.output_log.record(
                spec.cwd.clone(),
                cmd_display.clone(),
                exit_code,
                duration_ms,
                safe_stdout,
                safe_stderr,
                success,
            );
        }

        tracing::debug!(
            cmd = %cmd_display,
            exit_code = ?exit_code,
            duration_ms,
            success,
            "git command finished"
        );

        Ok(GitCommandOutput {
            exit_code,
            stdout: stdout_bytes,
            stderr: stderr_bytes,
            duration_ms,
            success,
        })
    }

    /// Executes a command and returns `Err(GitError::CommandFailed)` on non-zero exit.
    pub fn run(&self, spec: &GitCommandSpec) -> GitResult<GitCommandOutput> {
        let out = self.run_raw(spec)?;
        if out.success {
            Ok(out)
        } else {
            let stderr = redact_text_secrets(out.stderr_lossy().trim());
            let stdout = redact_text_secrets(out.stdout_lossy().trim());
            let combined = match (stderr.is_empty(), stdout.is_empty()) {
                (true, _) => stdout.clone(),
                (false, true) => stderr.clone(),
                (false, false) => format!("{stderr}\n{stdout}"),
            };
            if combined.contains("CONFLICT") || combined.contains("Merge conflict") {
                return Err(GitError::ConflictDetected(combined));
            }
            Err(GitError::CommandFailed {
                command: format_command_display(&spec.args),
                exit_code: out.exit_code,
                stderr: if stderr.is_empty() { stdout } else { stderr },
            })
        }
    }
}

impl CommandRunner for SystemGitRunner {
    fn run_raw(&self, spec: &GitCommandSpec) -> GitResult<GitCommandOutput> {
        SystemGitRunner::run_raw(self, spec)
    }

    fn run(&self, spec: &GitCommandSpec) -> GitResult<GitCommandOutput> {
        SystemGitRunner::run(self, spec)
    }

    fn git_executable(&self) -> &Path {
        SystemGitRunner::git_executable(self)
    }

    fn output_log(&self) -> &OutputLog {
        SystemGitRunner::output_log(self)
    }
}
