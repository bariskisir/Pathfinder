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
}
