use crate::error::GitResult;
use crate::repo::GitRepository;
use crate::runner::GitCommandSpec;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubmoduleStatusKind {
    Clean,
    Uninitialized,
    ModifiedCommit,
    MergeConflict,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubmoduleInfo {
    pub path: String,
    pub commit_hash: String,
    pub status: SubmoduleStatusKind,
    pub describe: Option<String>,
}

impl GitRepository {
    pub fn list_submodules(&self) -> GitResult<Vec<SubmoduleInfo>> {
        // Fast-path: avoid spawning `git submodule` (which invokes shell/MSYS2 on Windows)
        // when the repository does not even define a `.gitmodules` file.
        if !self.root().join(".gitmodules").exists() {
            return Ok(Vec::new());
        }
        let out = self
            .runner()
            .run_raw(&GitCommandSpec::new(self.root(), ["submodule", "status"]).silent())?;
        if !out.success {
            return Ok(Vec::new());
        }
        let mut items = Vec::new();
        for line in out.stdout_lossy().lines() {
            if line.len() < 42 {
                continue;
            }
            let prefix = line.as_bytes()[0] as char;
            let status = match prefix {
                '-' => SubmoduleStatusKind::Uninitialized,
                '+' => SubmoduleStatusKind::ModifiedCommit,
                'U' => SubmoduleStatusKind::MergeConflict,
                _ => SubmoduleStatusKind::Clean,
            };
            let rest = &line[1..];
            let Some((hash, after_hash)) = rest.split_once(' ') else {
                continue;
            };
            let (path, describe) = if status != SubmoduleStatusKind::Uninitialized
                && after_hash.ends_with(')')
                && let Some(idx) = after_hash.rfind(" (")
            {
                (
                    &after_hash[..idx],
                    Some(after_hash[idx + 2..after_hash.len() - 1].to_string()),
                )
            } else {
                (after_hash, None)
            };
            if path.is_empty() {
                continue;
            }
            items.push(SubmoduleInfo {
                path: path.to_string(),
                commit_hash: hash.to_string(),
                status,
                describe,
            });
        }
        Ok(items)
    }

    pub fn add_submodule(&self, url: &str, path: &str) -> GitResult<()> {
        self.runner().run(&GitCommandSpec::new(
            self.root(),
            [
                "-c",
                "protocol.file.allow=always",
                "submodule",
                "add",
                url,
                path,
            ],
        ))?;
        Ok(())
    }

    pub fn update_submodules(&self, init: bool, recursive: bool) -> GitResult<()> {
        let mut args = vec![
            "-c".to_string(),
            "protocol.file.allow=always".to_string(),
            "submodule".to_string(),
            "update".to_string(),
        ];
        if init {
            args.push("--init".to_string());
        }
        if recursive {
            args.push("--recursive".to_string());
        }
        self.runner().run(&GitCommandSpec::new(self.root(), args))?;
        Ok(())
    }

    pub fn sync_submodules(&self, recursive: bool) -> GitResult<()> {
        let mut args = vec!["submodule".to_string(), "sync".to_string()];
        if recursive {
            args.push("--recursive".to_string());
        }
        self.runner().run(&GitCommandSpec::new(self.root(), args))?;
        Ok(())
    }

    pub fn deinit_submodule(&self, path: &str, force: bool) -> GitResult<()> {
        let mut args = vec!["submodule".to_string(), "deinit".to_string()];
        if force {
            args.push("-f".to_string());
        }
        args.push("--".to_string());
        args.push(path.to_string());
        self.runner().run(&GitCommandSpec::new(self.root(), args))?;
        Ok(())
    }

    pub fn reset_submodules(&self) -> GitResult<()> {
        self.runner().run(&GitCommandSpec::new(
            self.root(),
            [
                "-c",
                "protocol.file.allow=always",
                "submodule",
                "update",
                "--init",
                "--force",
                "--recursive",
            ],
        ))?;
        Ok(())
    }

    fn resolve_submodule_config_name(&self, path: &str) -> GitResult<String> {
        let trimmed = path.trim().trim_end_matches('/');
        if trimmed.is_empty() {
            return Err(crate::error::GitError::InvalidInput(
                "submodule path cannot be empty".to_string(),
            ));
        }
        let gitmodules = self.root().join(".gitmodules");
        if gitmodules.exists()
            && let Ok(out) = self.runner().run_raw(
                &GitCommandSpec::new(
                    self.root(),
                    [
                        "--no-optional-locks",
                        "config",
                        "-f",
                        ".gitmodules",
                        "--get-regexp",
                        r"^submodule\..*\.path$",
                    ],
                )
                .silent(),
            )
            && out.success
        {
            for line in out.stdout_lossy().lines() {
                if let Some((key, val)) = line.split_once(char::is_whitespace)
                    && val.trim() == trimmed
                    && let Some(inner) = key.strip_prefix("submodule.")
                    && let Some(name) = inner.strip_suffix(".path")
                {
                    return Ok(name.to_string());
                }
            }
        }
        Ok(trimmed.to_string())
    }

    /// Marks a submodule as active or inactive in local `.git/config`.
    pub fn set_submodule_active(&self, path: &str, active: bool) -> GitResult<()> {
        let name = self.resolve_submodule_config_name(path)?;
        let key = format!("submodule.{name}.active");
        let val = if active { "true" } else { "false" };
        self.runner().run(&GitCommandSpec::new(
            self.root(),
            ["config", "--local", "--bool", &key, val],
        ))?;
        Ok(())
    }

    /// Deinitializes a submodule and unregisters its local `.git/config` entry.
    pub fn unregister_submodule(&self, path: &str) -> GitResult<()> {
        let trimmed = path.trim().trim_end_matches('/');
        if trimmed.is_empty() {
            return Err(crate::error::GitError::InvalidInput(
                "submodule path cannot be empty".to_string(),
            ));
        }
        let name = self.resolve_submodule_config_name(trimmed)?;
        self.runner().run(&GitCommandSpec::new(
            self.root(),
            ["submodule", "deinit", "-f", "--", trimmed],
        ))?;
        let section = format!("submodule.{name}");
        let _ = self.runner().run_raw(&GitCommandSpec::new(
            self.root(),
            ["config", "--local", "--remove-section", &section],
        ));
        Ok(())
    }

    /// Summarizes gitlink / submodule pointer changes in the working tree (`git diff --submodule=short`).
    pub fn list_submodule_changes(
        &self,
        path: Option<&str>,
    ) -> GitResult<Vec<SubmoduleChangeEntry>> {
        let mut args = vec![
            "--no-optional-locks".to_string(),
            "diff".to_string(),
            "--submodule=short".to_string(),
        ];
        if let Some(p) = path
            && !p.trim().is_empty()
        {
            args.push("--".to_string());
            args.push(p.trim().to_string());
        }
        let out = self
            .runner()
            .run(&GitCommandSpec::new(self.root(), args).silent())?;
        Ok(parse_submodule_changes(&out.stdout_lossy()))
    }
}

/// Summary of an uncommitted or modified submodule pointer update.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SubmoduleChangeEntry {
    pub path: String,
    pub old_oid: Option<String>,
    pub new_oid: Option<String>,
    pub commits_summary: String,
}

fn parse_submodule_changes(raw: &str) -> Vec<SubmoduleChangeEntry> {
    let mut entries = Vec::new();
    let mut current: Option<SubmoduleChangeEntry> = None;
    for line in raw.lines() {
        if let Some(rest) = line.strip_prefix("Submodule ") {
            if let Some(prev) = current.take() {
                entries.push(prev);
            }
            let (head, summary) = rest.split_once(':').unwrap_or((rest, ""));
            let mut tokens = head.split_whitespace();
            let path = tokens.next().unwrap_or_default().to_string();
            let range = tokens.next().unwrap_or_default();
            let (old_oid, new_oid) = if let Some((old_part, new_part)) = range.split_once("..") {
                (
                    (!old_part.is_empty()).then(|| old_part.to_string()),
                    (!new_part.is_empty()).then(|| new_part.to_string()),
                )
            } else {
                (None, None)
            };
            if !path.is_empty() {
                current = Some(SubmoduleChangeEntry {
                    path,
                    old_oid,
                    new_oid,
                    commits_summary: summary.trim().to_string(),
                });
            }
        } else if let Some(entry) = current.as_mut()
            && (line.starts_with("  >") || line.starts_with("  <"))
        {
            if !entry.commits_summary.is_empty() {
                entry.commits_summary.push('\n');
            }
            entry.commits_summary.push_str(line.trim());
        }
    }
    if let Some(prev) = current.take() {
        entries.push(prev);
    }
    entries
}
