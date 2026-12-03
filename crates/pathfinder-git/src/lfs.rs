use crate::error::GitResult;
use crate::repo::GitRepository;
use crate::runner::GitCommandSpec;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LfsLockInfo {
    pub id: String,
    pub path: String,
    pub owner: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LfsStatusInfo {
    pub installed: bool,
    pub version: Option<String>,
    pub tracked_patterns: Vec<String>,
    pub tracked_files: Vec<String>,
}

impl GitRepository {
    pub fn lfs_version(&self) -> Option<String> {
        let out = self
            .runner
            .run_raw(&GitCommandSpec::new(&self.root, ["lfs", "version"]).silent())
            .ok()?;
        if out.success {
            let s = out.stdout_lossy().trim().to_string();
            (!s.is_empty()).then_some(s)
        } else {
            None
        }
    }

    pub fn lfs_status(&self) -> GitResult<LfsStatusInfo> {
        let version = self.lfs_version();
        let installed = version.is_some();
        let tracked_patterns = self.lfs_tracked_patterns();
        let tracked_files = if installed {
            self.runner
                .run_raw(&GitCommandSpec::new(&self.root, ["lfs", "ls-files", "-n"]).silent())
                .ok()
                .filter(|o| o.success)
                .map(|o| {
                    o.stdout_lossy()
                        .lines()
                        .map(|l| l.trim().to_string())
                        .filter(|l| !l.is_empty())
                        .collect()
                })
                .unwrap_or_default()
        } else {
            Vec::new()
        };

        Ok(LfsStatusInfo {
            installed,
            version,
            tracked_patterns,
            tracked_files,
        })
    }

    /// Reads LFS tracking patterns directly from `.gitattributes` (works even without `git-lfs` installed).
    pub fn lfs_tracked_patterns(&self) -> Vec<String> {
        let attrs = self.root.join(".gitattributes");
        let Ok(raw) = std::fs::read_to_string(attrs) else {
            return Vec::new();
        };
        raw.lines()
            .filter_map(|line| {
                let t = line.trim();
                if t.is_empty() || t.starts_with('#') || !t.contains("filter=lfs") {
                    return None;
                }
                t.split_whitespace().next().map(ToString::to_string)
            })
            .collect()
    }

    pub fn lfs_install(&self) -> GitResult<()> {
        self.runner.run(&GitCommandSpec::new(
            &self.root,
            ["lfs", "install", "--local"],
        ))?;
        Ok(())
    }

    pub fn lfs_track(&self, pattern: &str) -> GitResult<()> {
        if self.lfs_version().is_some() {
            self.runner
                .run(&GitCommandSpec::new(&self.root, ["lfs", "track", pattern]))?;
        } else {
            self.add_gitattribute_rule(&format!(
                "{} filter=lfs diff=lfs merge=lfs -text",
                pattern.trim()
            ))?;
        }
        Ok(())
    }

    pub fn lfs_untrack(&self, pattern: &str) -> GitResult<()> {
        if self.lfs_version().is_some() {
            self.runner.run(&GitCommandSpec::new(
                &self.root,
                ["lfs", "untrack", pattern],
            ))?;
        } else {
            let attrs = self.root.join(".gitattributes");
            if let Ok(raw) = std::fs::read_to_string(&attrs) {
                let pat = pattern.trim();
                let filtered: Vec<&str> = raw
                    .lines()
                    .filter(|l| {
                        !(l.split_whitespace().next() == Some(pat) && l.contains("filter=lfs"))
                    })
                    .collect();
                std::fs::write(&attrs, format!("{}\n", filtered.join("\n")))?;
            }
        }
        Ok(())
    }

    pub fn lfs_pull(&self) -> GitResult<()> {
        self.runner
            .run(&GitCommandSpec::new(&self.root, ["lfs", "pull"]))?;
        Ok(())
    }

    pub fn lfs_fetch(&self) -> GitResult<()> {
        self.runner
            .run(&GitCommandSpec::new(&self.root, ["lfs", "fetch"]))?;
        Ok(())
    }

    pub fn lfs_push(&self, remote: &str) -> GitResult<()> {
        self.runner.run(&GitCommandSpec::new(
            &self.root,
            ["lfs", "push", remote, "--all"],
        ))?;
        Ok(())
    }

    pub fn lfs_prune(&self) -> GitResult<String> {
        let out = self
            .runner
            .run(&GitCommandSpec::new(&self.root, ["lfs", "prune"]))?;
        Ok(out.stdout_lossy())
    }

    pub fn lfs_locks(&self) -> GitResult<Vec<LfsLockInfo>> {
        let out = self
            .runner
            .run_raw(&GitCommandSpec::new(&self.root, ["lfs", "locks"]).silent())?;
        if !out.success {
            return Ok(Vec::new());
        }
        let mut locks = Vec::new();
        for line in out.stdout_lossy().lines() {
            let parts: Vec<&str> = line.split('\t').map(str::trim).collect();
            if parts.len() >= 3 {
                locks.push(LfsLockInfo {
                    path: parts[0].to_string(),
                    owner: parts[1].to_string(),
                    id: parts[2].trim_start_matches("ID:").to_string(),
                });
            }
        }
        Ok(locks)
    }

    pub fn lfs_lock(&self, rel_path: &str) -> GitResult<()> {
        self.runner
            .run(&GitCommandSpec::new(&self.root, ["lfs", "lock", rel_path]))?;
        Ok(())
    }

    pub fn lfs_unlock(&self, rel_path: &str, force: bool) -> GitResult<()> {
        let mut args = vec!["lfs".to_string(), "unlock".to_string()];
        if force {
            args.push("--force".to_string());
        }
        args.push(rel_path.to_string());
        self.runner.run(&GitCommandSpec::new(&self.root, args))?;
        Ok(())
    }
}
