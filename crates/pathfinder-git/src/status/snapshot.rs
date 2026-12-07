use super::types::FileStatusEntry;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BranchHeadInfo {
    pub oid: Option<String>,
    pub head_name: Option<String>,
    pub upstream: Option<String>,
    pub ahead: usize,
    pub behind: usize,
    pub is_unborn: bool,
}

impl BranchHeadInfo {
    pub fn display_name(&self) -> String {
        if let Some(name) = &self.head_name {
            name.clone()
        } else if let Some(oid) = &self.oid {
            let short = pathfinder_core::truncate_chars(oid, 7);
            format!("HEAD ({short})")
        } else {
            "(unborn)".to_string()
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum RepoOperationState {
    #[default]
    Normal,
    Merging,
    Rebasing {
        current: Option<usize>,
        total: Option<usize>,
        interactive: bool,
    },
    CherryPicking,
    Reverting,
    Bisecting,
}

impl RepoOperationState {
    pub fn is_in_progress(&self) -> bool {
        !matches!(self, RepoOperationState::Normal)
    }

    pub fn banner_label(&self) -> Option<String> {
        match self {
            RepoOperationState::Normal => None,
            RepoOperationState::Merging => Some("Merge in progress".to_string()),
            RepoOperationState::Rebasing {
                current,
                total,
                interactive,
            } => {
                let kind = if *interactive {
                    "Interactive Rebase"
                } else {
                    "Rebase"
                };
                match (current, total) {
                    (Some(c), Some(t)) => Some(format!("{kind} in progress ({c}/{t})")),
                    _ => Some(format!("{kind} in progress")),
                }
            }
            RepoOperationState::CherryPicking => Some("Cherry-Pick in progress".to_string()),
            RepoOperationState::Reverting => Some("Revert in progress".to_string()),
            RepoOperationState::Bisecting => Some("Git Bisect in progress".to_string()),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepoStatusSnapshot {
    pub repo_root: PathBuf,
    pub branch: BranchHeadInfo,
    pub operation: RepoOperationState,
    pub entries: Vec<FileStatusEntry>,
}

impl RepoStatusSnapshot {
    pub fn staged_count(&self) -> usize {
        self.entries.iter().filter(|e| e.is_staged()).count()
    }

    pub fn unstaged_count(&self) -> usize {
        self.entries
            .iter()
            .filter(|e| e.is_unstaged() && !e.is_untracked())
            .count()
    }

    pub fn untracked_count(&self) -> usize {
        self.entries.iter().filter(|e| e.is_untracked()).count()
    }

    pub fn conflict_count(&self) -> usize {
        self.entries.iter().filter(|e| e.is_conflict).count()
    }

    pub fn conflict_paths(&self) -> Vec<String> {
        self.entries
            .iter()
            .filter(|e| e.is_conflict)
            .map(|e| e.path.clone())
            .collect()
    }
}
