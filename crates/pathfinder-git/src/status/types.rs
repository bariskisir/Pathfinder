use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use std::time::UNIX_EPOCH;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FileChangeKind {
    Unmodified,
    Modified,
    Added,
    Deleted,
    Renamed,
    Copied,
    TypeChanged,
    Untracked,
    Ignored,
    Conflict,
    AssumeUnchanged,
    SkipWorktree,
}

impl FileChangeKind {
    pub fn short_badge(self) -> &'static str {
        match self {
            FileChangeKind::Unmodified => "",
            FileChangeKind::Modified => "M",
            FileChangeKind::Added => "A",
            FileChangeKind::Deleted => "D",
            FileChangeKind::Renamed => "R",
            FileChangeKind::Copied => "C",
            FileChangeKind::TypeChanged => "T",
            FileChangeKind::Untracked => "?",
            FileChangeKind::Ignored => "I",
            FileChangeKind::Conflict => "!",
            FileChangeKind::AssumeUnchanged => "h",
            FileChangeKind::SkipWorktree => "S",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            FileChangeKind::Unmodified => "Unchanged",
            FileChangeKind::Modified => "Modified",
            FileChangeKind::Added => "Added",
            FileChangeKind::Deleted => "Deleted",
            FileChangeKind::Renamed => "Renamed",
            FileChangeKind::Copied => "Copied",
            FileChangeKind::TypeChanged => "Type Changed",
            FileChangeKind::Untracked => "Untracked",
            FileChangeKind::Ignored => "Ignored",
            FileChangeKind::Conflict => "Conflict",
            FileChangeKind::AssumeUnchanged => "Assume-Unchanged",
            FileChangeKind::SkipWorktree => "Skipped",
        }
    }

    pub(super) fn from_porcelain_char(c: char) -> Self {
        match c {
            'M' => FileChangeKind::Modified,
            'A' => FileChangeKind::Added,
            'D' => FileChangeKind::Deleted,
            'R' => FileChangeKind::Renamed,
            'C' => FileChangeKind::Copied,
            'T' => FileChangeKind::TypeChanged,
            'U' => FileChangeKind::Conflict,
            '.' | ' ' => FileChangeKind::Unmodified,
            _ => FileChangeKind::Modified,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubmoduleDirtyInfo {
    pub commit_changed: bool,
    pub tracked_changes: bool,
    pub untracked_changes: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileStatusEntry {
    pub path: String,
    pub orig_path: Option<String>,
    pub index: FileChangeKind,
    pub worktree: FileChangeKind,
    pub is_conflict: bool,
    pub conflict_code: Option<String>,
    pub is_submodule: bool,
    pub submodule: Option<SubmoduleDirtyInfo>,
    pub size_bytes: Option<u64>,
    pub modified_unix: Option<i64>,
}

impl FileStatusEntry {
    pub fn file_name(&self) -> &str {
        self.path.rsplit('/').next().unwrap_or(&self.path)
    }

    pub fn relative_dir(&self) -> &str {
        match self.path.rfind('/') {
            Some(idx) => &self.path[..idx],
            None => "",
        }
    }

    pub fn is_staged(&self) -> bool {
        !matches!(
            self.index,
            FileChangeKind::Unmodified
                | FileChangeKind::Untracked
                | FileChangeKind::Ignored
                | FileChangeKind::AssumeUnchanged
                | FileChangeKind::SkipWorktree
        ) && !self.is_conflict
    }

    pub fn is_unstaged(&self) -> bool {
        !matches!(
            self.worktree,
            FileChangeKind::Unmodified
                | FileChangeKind::Ignored
                | FileChangeKind::AssumeUnchanged
                | FileChangeKind::SkipWorktree
        ) && !self.is_conflict
    }

    pub fn is_untracked(&self) -> bool {
        self.worktree == FileChangeKind::Untracked
    }

    pub fn is_ignored(&self) -> bool {
        self.worktree == FileChangeKind::Ignored
    }

    pub fn is_assume_unchanged(&self) -> bool {
        self.worktree == FileChangeKind::AssumeUnchanged
    }

    pub fn is_skip_worktree(&self) -> bool {
        self.worktree == FileChangeKind::SkipWorktree
    }

    pub fn is_unchanged(&self) -> bool {
        self.index == FileChangeKind::Unmodified
            && self.worktree == FileChangeKind::Unmodified
            && !self.is_conflict
    }

    pub fn primary_change_kind(&self) -> FileChangeKind {
        if self.is_conflict {
            FileChangeKind::Conflict
        } else if self.worktree != FileChangeKind::Unmodified {
            self.worktree
        } else {
            self.index
        }
    }

    pub fn populate_fs_metadata(&mut self, repo_root: &Path) {
        let full = repo_root.join(&self.path);
        if let Ok(meta) = fs::metadata(full) {
            self.size_bytes = Some(meta.len());
            if let Ok(mtime) = meta.modified()
                && let Ok(dur) = mtime.duration_since(UNIX_EPOCH)
            {
                self.modified_unix = Some(dur.as_secs() as i64);
            }
        }
    }
}
