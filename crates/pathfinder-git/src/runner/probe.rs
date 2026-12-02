use super::{GitCommandSpec, GitInstallationStatus, SystemGitRunner};
use crate::error::{GitError, GitResult};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

impl SystemGitRunner {
    /// Probes whether the system has a working `git` installation.
    pub fn probe_installation(&self) -> GitInstallationStatus {
        let mut searched = Vec::new();

        if self.explicit_override {
            searched.push(self.git_executable.clone());
            if let Ok(version) = probe_git_binary(&self.git_executable) {
                return GitInstallationStatus::Available {
                    executable: self.git_executable.clone(),
                    version,
                };
            }
            return GitInstallationStatus::Missing {
                configured: Some(self.git_executable.clone()),
                searched,
                install_hint: platform_install_hint().to_string(),
            };
        }

        // 1. Standard PATH lookup (`git`)
        let path_git = PathBuf::from("git");
        searched.push(path_git.clone());
        if let Ok(version) = probe_git_binary(&path_git) {
            return GitInstallationStatus::Available {
                executable: path_git,
                version,
            };
        }

        // 2. Fallback to standard platform installation directories
        for candidate in standard_git_candidates() {
            searched.push(candidate.clone());
            if candidate.is_file()
                && let Ok(version) = probe_git_binary(&candidate)
            {
                return GitInstallationStatus::Available {
                    executable: candidate,
                    version,
                };
            }
        }

        GitInstallationStatus::Missing {
            configured: None,
            searched,
            install_hint: platform_install_hint().to_string(),
        }
    }

    pub fn git_version(&self) -> GitResult<String> {
        probe_git_binary(&self.git_executable)
    }

    /// Reads a global Git configuration key (`git config --global --get <key>`).
    pub fn global_config_get(&self, key: &str) -> GitResult<Option<String>> {
        let cwd = std::env::current_dir().unwrap_or_else(|_| std::env::temp_dir());
        let out =
            self.run_raw(&GitCommandSpec::new(cwd, ["config", "--global", "--get", key]).silent())?;
        if out.success {
            Ok(Some(out.stdout_lossy().trim().to_string()))
        } else {
            Ok(None)
        }
    }

    /// Sets or unsets a global Git configuration key (`git config --global <key> <value>`).
    pub fn global_config_set(&self, key: &str, value: &str) -> GitResult<()> {
        let cwd = std::env::current_dir().unwrap_or_else(|_| std::env::temp_dir());
        let trimmed = value.trim();
        if trimmed.is_empty() {
            let _ = self.run_raw(&GitCommandSpec::new(
                cwd,
                ["config", "--global", "--unset", key],
            ))?;
        } else {
            self.run(&GitCommandSpec::new(
                cwd,
                ["config", "--global", key, trimmed],
            ))?;
        }
        Ok(())
    }
}

fn probe_git_binary(executable: &Path) -> GitResult<String> {
    let mut cmd = Command::new(executable);
    cmd.arg("--version")
        .env("GIT_TERMINAL_PROMPT", "0")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let out = cmd.output()?;
    if out.status.success() {
        let version = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if !version.is_empty() {
            return Ok(version);
        }
    }
    Err(GitError::CommandFailed {
        command: format!("{} --version", executable.display()),
        exit_code: out.status.code(),
        stderr: String::from_utf8_lossy(&out.stderr).trim().to_string(),
    })
}

fn standard_git_candidates() -> Vec<PathBuf> {
    let mut list = Vec::new();

    #[cfg(target_os = "windows")]
    {
        list.push(PathBuf::from(r"C:\Program Files\Git\cmd\git.exe"));
        list.push(PathBuf::from(r"C:\Program Files\Git\bin\git.exe"));
        list.push(PathBuf::from(r"C:\Program Files (x86)\Git\cmd\git.exe"));
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            list.push(PathBuf::from(local).join(r"Programs\Git\cmd\git.exe"));
        }
    }

    #[cfg(target_os = "macos")]
    {
        list.push(PathBuf::from("/opt/homebrew/bin/git"));
        list.push(PathBuf::from("/usr/local/bin/git"));
        list.push(PathBuf::from("/usr/bin/git"));
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        list.push(PathBuf::from("/usr/bin/git"));
        list.push(PathBuf::from("/usr/local/bin/git"));
    }

    list
}

fn platform_install_hint() -> &'static str {
    #[cfg(target_os = "windows")]
    {
        "Install Git for Windows from https://git-scm.com/download/win or run `winget install Git.Git`."
    }
    #[cfg(target_os = "macos")]
    {
        "Run `xcode-select --install` or `brew install git`."
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        "Install Git using your distribution package manager (e.g. `sudo apt install git`)."
    }
}
