use crate::error::{GitError, GitResult};
use crate::repo::GitRepository;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GitHookInfo {
    pub name: String,
    pub enabled: bool,
    pub path: PathBuf,
    pub size_bytes: u64,
}

impl GitRepository {
    pub fn hooks_dir(&self) -> PathBuf {
        self.config_get("core.hooksPath")
            .ok()
            .flatten()
            .filter(|p| !p.trim().is_empty())
            .map(|p| {
                let pb = PathBuf::from(p);
                if pb.is_absolute() {
                    pb
                } else {
                    self.root.join(pb)
                }
            })
            .unwrap_or_else(|| self.common_git_dir().join("hooks"))
    }

    pub fn list_hooks(&self) -> GitResult<Vec<GitHookInfo>> {
        let dir = self.hooks_dir();
        if !dir.is_dir() {
            return Ok(Vec::new());
        }
        let mut hooks = Vec::new();
        for entry in fs::read_dir(&dir)?.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let raw_name = entry.file_name().to_string_lossy().into_owned();
            let (name, enabled) = if let Some(base) = raw_name.strip_suffix(".sample") {
                (base.to_string(), false)
            } else if let Some(base) = raw_name.strip_suffix(".disabled") {
                (base.to_string(), false)
            } else {
                (raw_name, true)
            };
            let size_bytes = entry.metadata().map(|m| m.len()).unwrap_or(0);
            hooks.push(GitHookInfo {
                name,
                enabled,
                path,
                size_bytes,
            });
        }
        hooks.sort_by(|a, b| a.name.cmp(&b.name).then(b.enabled.cmp(&a.enabled)));
        Ok(hooks)
    }

    pub fn write_hook(&self, name: &str, script: &str, enabled: bool) -> GitResult<PathBuf> {
        let clean = name.trim();
        if clean.is_empty() || clean.contains('/') || clean.contains('\\') {
            return Err(GitError::InvalidInput("invalid hook name".into()));
        }
        let dir = self.hooks_dir();
        fs::create_dir_all(&dir)?;
        let target = if enabled {
            dir.join(clean)
        } else {
            dir.join(format!("{clean}.disabled"))
        };
        fs::write(&target, script)?;
        #[cfg(unix)]
        if enabled {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = fs::metadata(&target)?.permissions();
            perms.set_mode(0o755);
            fs::set_permissions(&target, perms)?;
        }
        Ok(target)
    }

    pub fn toggle_hook(&self, name: &str, enable: bool) -> GitResult<()> {
        let dir = self.hooks_dir();
        let active = dir.join(name);
        let disabled = dir.join(format!("{name}.disabled"));
        let sample = dir.join(format!("{name}.sample"));

        if enable {
            if disabled.is_file() {
                fs::rename(&disabled, &active)?;
            } else if sample.is_file() && !active.is_file() {
                fs::copy(&sample, &active)?;
            }
            #[cfg(unix)]
            if active.is_file() {
                use std::os::unix::fs::PermissionsExt;
                let mut perms = fs::metadata(&active)?.permissions();
                perms.set_mode(0o755);
                fs::set_permissions(&active, perms)?;
            }
        } else if active.is_file() {
            fs::rename(&active, &disabled)?;
        }
        Ok(())
    }
}
