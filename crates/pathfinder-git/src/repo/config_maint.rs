use crate::error::GitResult;
use crate::repo::{ConfigEntry, GitRepository};
use crate::runner::GitCommandSpec;

impl GitRepository {
    pub fn config_list_local(&self) -> GitResult<Vec<ConfigEntry>> {
        let out = self.runner.run_raw(
            &GitCommandSpec::new(&self.root, ["config", "--local", "--list", "-z"]).silent(),
        )?;
        if !out.success {
            return Ok(Vec::new());
        }
        let mut entries = Vec::new();
        for tok in out.stdout.split(|&b| b == 0) {
            if tok.is_empty() {
                continue;
            }
            let s = String::from_utf8_lossy(tok);
            if let Some((k, v)) = s.split_once('\n') {
                entries.push(ConfigEntry {
                    key: k.to_string(),
                    value: v.to_string(),
                });
            }
        }
        Ok(entries)
    }

    pub fn config_get(&self, key: &str) -> GitResult<Option<String>> {
        let out = self
            .runner
            .run_raw(&GitCommandSpec::new(&self.root, ["config", "--get", key]).silent())?;
        if out.success {
            Ok(Some(out.stdout_lossy().trim().to_string()))
        } else {
            Ok(None)
        }
    }

    pub fn config_set_local(&self, key: &str, value: &str) -> GitResult<()> {
        self.runner.run(&GitCommandSpec::new(
            &self.root,
            ["config", "--local", key, value],
        ))?;
        Ok(())
    }

    pub fn config_unset_local(&self, key: &str) -> GitResult<()> {
        let _ = self.runner.run_raw(&GitCommandSpec::new(
            &self.root,
            ["config", "--local", "--unset", key],
        ))?;
        Ok(())
    }

    pub fn config_list_global(&self) -> GitResult<Vec<ConfigEntry>> {
        let out = self.runner.run_raw(
            &GitCommandSpec::new(&self.root, ["config", "--global", "--list", "-z"]).silent(),
        )?;
        if !out.success {
            return Ok(Vec::new());
        }
        let mut entries = Vec::new();
        for tok in out.stdout.split(|&b| b == 0) {
            if tok.is_empty() {
                continue;
            }
            let s = String::from_utf8_lossy(tok);
            if let Some((k, v)) = s.split_once('\n') {
                entries.push(ConfigEntry {
                    key: k.to_string(),
                    value: v.to_string(),
                });
            }
        }
        Ok(entries)
    }

    /// Resolves the user's global `~/.gitconfig` path if detectable.
    pub fn user_config_path() -> Option<std::path::PathBuf> {
        std::env::var_os("USERPROFILE")
            .or_else(|| std::env::var_os("HOME"))
            .map(|h| std::path::PathBuf::from(h).join(".gitconfig"))
    }

    pub fn gc(&self) -> GitResult<String> {
        let out = self.runner.run(&GitCommandSpec::new(&self.root, ["gc"]))?;
        Ok(format!("{}{}", out.stdout_lossy(), out.stderr_lossy()))
    }

    pub fn gc_aggressive(&self) -> GitResult<String> {
        let out = self
            .runner
            .run(&GitCommandSpec::new(&self.root, ["gc", "--aggressive"]))?;
        Ok(format!("{}{}", out.stdout_lossy(), out.stderr_lossy()))
    }

    pub fn prune(&self) -> GitResult<String> {
        let out = self
            .runner
            .run(&GitCommandSpec::new(&self.root, ["prune"]))?;
        Ok(format!("{}{}", out.stdout_lossy(), out.stderr_lossy()))
    }

    pub fn fsck(&self) -> GitResult<String> {
        let out = self
            .runner
            .run(&GitCommandSpec::new(&self.root, ["fsck", "--full"]))?;
        Ok(format!("{}{}", out.stdout_lossy(), out.stderr_lossy()))
    }

    /// Returns the installed `git --version` output string.
    pub fn git_version_output(&self) -> GitResult<String> {
        let out = self
            .runner
            .run(&GitCommandSpec::new(&self.root, ["--version"]).silent())?;
        Ok(out.stdout_lossy().trim().to_string())
    }

    /// Returns the installed `git lfs version` output or a readable availability message.
    pub fn git_lfs_version_output(&self) -> GitResult<String> {
        let out = self
            .runner
            .run_raw(&GitCommandSpec::new(&self.root, ["lfs", "version"]).silent())?;
        if out.success {
            Ok(out.stdout_lossy().trim().to_string())
        } else {
            let err = out.stderr_lossy();
            let detail = err.trim();
            Ok(if detail.is_empty() {
                "git-lfs is not installed or unavailable".to_string()
            } else {
                format!("git-lfs unavailable: {detail}")
            })
        }
    }

    /// Lists all active Git config entries along with their origin (`file:...`, `command line:`).
    pub fn git_config_list_with_origin(&self) -> GitResult<Vec<ConfigOriginEntry>> {
        let out = self.runner.run_raw(
            &GitCommandSpec::new(
                &self.root,
                [
                    "--no-optional-locks",
                    "config",
                    "--list",
                    "--show-origin",
                    "-z",
                ],
            )
            .silent(),
        )?;
        if !out.success {
            return Ok(Vec::new());
        }
        let tokens: Vec<String> = out
            .stdout
            .split(|&b| b == 0)
            .filter(|s| !s.is_empty())
            .map(|s| String::from_utf8_lossy(s).into_owned())
            .collect();
        let mut entries = Vec::with_capacity(tokens.len() / 2);
        let (pairs, _) = tokens.as_chunks::<2>();
        for pair in pairs {
            let origin = pair[0].trim().to_string();
            let (key, value) = match pair[1].split_once('\n') {
                Some((k, v)) => (k.trim().to_string(), v.to_string()),
                None => (pair[1].trim().to_string(), String::new()),
            };
            if !key.is_empty() {
                entries.push(ConfigOriginEntry {
                    scope_origin: origin,
                    key,
                    value,
                });
            }
        }
        Ok(entries)
    }
}

/// Git configuration entry paired with its source origin (`git config --show-origin`).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ConfigOriginEntry {
    pub scope_origin: String,
    pub key: String,
    pub value: String,
}
