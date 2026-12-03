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

    pub fn config_set_global(&self, key: &str, value: &str) -> GitResult<()> {
        self.runner.run(&GitCommandSpec::new(
            &self.root,
            ["config", "--global", key, value],
        ))?;
        Ok(())
    }

    pub fn config_unset_global(&self, key: &str) -> GitResult<()> {
        let _ = self.runner.run_raw(&GitCommandSpec::new(
            &self.root,
            ["config", "--global", "--unset", key],
        ))?;
        Ok(())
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
}
