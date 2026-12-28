use crate::git::error::GitResult;
use crate::git::repo::GitRepository;
use crate::git::runner::GitCommandSpec;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WorktreeStatusSummary {
    pub dirty_count: usize,
    pub ahead_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorktreeInfo {
    pub path: PathBuf,
    pub head_hash: Option<String>,
    pub branch: Option<String>,
    pub is_bare: bool,
    pub is_detached: bool,
    pub is_locked: bool,
    pub lock_reason: Option<String>,
    pub is_prunable: bool,
}

impl GitRepository {
    pub fn list_worktrees(&self) -> GitResult<Vec<WorktreeInfo>> {
        let out = self
            .runner()
            .run(&GitCommandSpec::new(self.root(), ["worktree", "list", "--porcelain", "-z"]).silent())?;
        Ok(parse_worktree_porcelain(&out.stdout_lossy()))
    }

    pub fn add_worktree(
        &self,
        path: &Path,
        branch_or_commit: &str,
        create_new_branch: Option<&str>,
    ) -> GitResult<()> {
        let mut args = vec!["worktree".to_string(), "add".to_string()];
        if let Some(new_b) = create_new_branch
            && !new_b.trim().is_empty()
        {
            args.push("-b".to_string());
            args.push(new_b.trim().to_string());
        }
        args.push("--".to_string());
        args.push(path.to_string_lossy().into_owned());
        if !branch_or_commit.trim().is_empty() {
            args.push(branch_or_commit.trim().to_string());
        }
        self.runner().run(&GitCommandSpec::new(self.root(), args))?;
        Ok(())
    }

    pub fn remove_worktree(&self, path: &Path, force: bool) -> GitResult<()> {
        let mut args = vec!["worktree".to_string(), "remove".to_string()];
        if force {
            args.push("--force".to_string());
        }
        args.push("--".to_string());
        args.push(path.to_string_lossy().into_owned());
        self.runner().run(&GitCommandSpec::new(self.root(), args))?;
        Ok(())
    }

    pub fn lock_worktree(&self, path: &Path, reason: Option<&str>) -> GitResult<()> {
        let mut args = vec!["worktree".to_string(), "lock".to_string()];
        if let Some(r) = reason
            && !r.trim().is_empty()
        {
            args.push("--reason".to_string());
            args.push(r.trim().to_string());
        }
        args.push("--".to_string());
        args.push(path.to_string_lossy().into_owned());
        self.runner().run(&GitCommandSpec::new(self.root(), args))?;
        Ok(())
    }

    pub fn unlock_worktree(&self, path: &Path) -> GitResult<()> {
        self.runner().run(&GitCommandSpec::new(self.root(), ["worktree", "unlock", &path.to_string_lossy()]))?;
        Ok(())
    }

    pub fn prune_worktrees(&self) -> GitResult<()> {
        self.runner().run(&GitCommandSpec::new(self.root(), ["worktree", "prune"]))?;
        Ok(())
    }

    pub fn worktree_status_summary(&self, worktree_path: &Path, base_ref: &str) -> WorktreeStatusSummary {
        let dirty_count = self
            .runner()
            .run(&GitCommandSpec::new(worktree_path, ["status", "--porcelain=v1", "-z"]).silent())
            .map(|out| count_porcelain_v1_z(&out.stdout_lossy()))
            .unwrap_or(0);
        let ahead_count = if !base_ref.is_empty() && !base_ref.starts_with('-') {
            let range = format!("{base_ref}..HEAD");
            self.runner()
                .run(&GitCommandSpec::new(worktree_path, ["rev-list", "--count", &range]).silent())
                .ok()
                .and_then(|out| out.stdout_lossy().trim().parse::<usize>().ok())
                .unwrap_or(0)
        } else {
            0
        };
        WorktreeStatusSummary { dirty_count, ahead_count }
    }
}

fn count_porcelain_v1_z(raw: &str) -> usize {
    let mut parts = raw.split('\0');
    let mut count = 0usize;
    while let Some(entry) = parts.next() {
        let bytes = entry.as_bytes();
        if bytes.len() < 3 {
            continue;
        }
        count += 1;
        if matches!(bytes[0], b'R' | b'C') || matches!(bytes[1], b'R' | b'C') {
            let _ = parts.next();
        }
    }
    count
}

fn parse_worktree_porcelain(raw: &str) -> Vec<WorktreeInfo> {
    let mut items = Vec::new();
    let mut current: Option<WorktreeInfo> = None;

    for line in raw.split('\0') {
        if line.is_empty() {
            if let Some(wt) = current.take() {
                items.push(wt);
            }
            continue;
        }
        if let Some(p) = line.strip_prefix("worktree ") {
            if let Some(wt) = current.take() {
                items.push(wt);
            }
            current = Some(WorktreeInfo {
                path: PathBuf::from(p),
                head_hash: None,
                branch: None,
                is_bare: false,
                is_detached: false,
                is_locked: false,
                lock_reason: None,
                is_prunable: false,
            });
        } else if let Some(wt) = current.as_mut() {
            if let Some(h) = line.strip_prefix("HEAD ") {
                wt.head_hash = Some(h.to_string());
            } else if let Some(b) = line.strip_prefix("branch ") {
                wt.branch = Some(b.strip_prefix("refs/heads/").unwrap_or(b).to_string());
            } else if line == "bare" {
                wt.is_bare = true;
            } else if line == "detached" {
                wt.is_detached = true;
            } else if let Some(reason) = line.strip_prefix("locked") {
                wt.is_locked = true;
                let r = reason.trim();
                if !r.is_empty() {
                    wt.lock_reason = Some(r.to_string());
                }
            } else if line.starts_with("prunable") {
                wt.is_prunable = true;
            }
        }
    }

    if let Some(wt) = current {
        items.push(wt);
    }
    items
}
