use super::types::format_command_display;
use super::{CommandRunner, GitCommandOutput, GitCommandSpec, GitInstallationStatus, OutputLog};
use crate::error::{GitError, GitResult};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Instant;

/// Executes system Git CLI commands cross-platform (Windows, macOS, Linux) with
/// UTF-8/unquoted-path safety, non-interactive prompt guards, hidden Windows consoles,
/// and live `OutputLog` tracking.
#[derive(Debug, Clone)]
pub struct SystemGitRunner {
    pub(super) git_executable: PathBuf,
    pub(super) explicit_override: bool,
    pub(super) output_log: OutputLog,
}

impl Default for SystemGitRunner {
    fn default() -> Self {
        Self::new(None, OutputLog::new())
    }
}

impl SystemGitRunner {
    pub fn new(git_executable: Option<PathBuf>, output_log: OutputLog) -> Self {
        let explicit_override = git_executable.is_some();
        Self {
            git_executable: git_executable.unwrap_or_else(|| PathBuf::from("git")),
            explicit_override,
            output_log,
        }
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
                },
                status,
            ),
            GitInstallationStatus::Missing { .. } => (runner, status),
        }
    }

    pub fn git_executable(&self) -> &Path {
        &self.git_executable
    }

    pub fn output_log(&self) -> &OutputLog {
        &self.output_log
    }

    /// Executes a command and returns raw output without converting non-zero exit codes into `Err`.
    pub fn run_raw(&self, spec: &GitCommandSpec) -> GitResult<GitCommandOutput> {
        let start = Instant::now();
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
        let output = if let Some(stdin_bytes) = &spec.stdin {
            let mut stdin = child.stdin.take();
            std::thread::scope(|s| {
                let writer = s.spawn(move || {
                    if let Some(mut pipe) = stdin.take() {
                        let _ = pipe.write_all(stdin_bytes);
                    }
                });
                let res = child.wait_with_output();
                let _ = writer.join();
                res
            })?
        } else {
            child.wait_with_output()?
        };
        let duration_ms = start.elapsed().as_millis() as u64;
        let success = output.status.success();
        let exit_code = output.status.code();

        if spec.record_output {
            let cmd_display = format_command_display(&spec.args);
            self.output_log.record(
                spec.cwd.clone(),
                cmd_display,
                exit_code,
                duration_ms,
                String::from_utf8_lossy(&output.stdout).into_owned(),
                String::from_utf8_lossy(&output.stderr).into_owned(),
                success,
            );
        }

        Ok(GitCommandOutput {
            exit_code,
            stdout: output.stdout,
            stderr: output.stderr,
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
            let stderr = out.stderr_lossy().trim().to_string();
            let stdout = out.stdout_lossy().trim().to_string();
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

    pub async fn run_async(&self, spec: GitCommandSpec) -> GitResult<GitCommandOutput> {
        let runner = self.clone();
        tokio::task::spawn_blocking(move || runner.run(&spec))
            .await
            .map_err(|e| GitError::Io(std::io::Error::other(e.to_string())))?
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
