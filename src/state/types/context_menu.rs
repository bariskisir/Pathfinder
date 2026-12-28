use crate::state::BranchSectionKind;
use gpui_kit::{Pixels, Point};
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContextMenuTarget {
    Repository {
        path: PathBuf,
        name: String,
        is_open: bool,
        favorite: bool,
    },
    Worktree {
        path: PathBuf,
        name: String,
        branch: Option<String>,
        is_locked: bool,
    },
    WorktreeFolder {
        key: String,
        label: String,
        expanded: bool,
        descendants: Vec<PathBuf>,
    },
    RepoGroup {
        name: String,
        expanded: bool,
    },
    Directory {
        rel_path: String,
        name: String,
    },
    LocalBranch {
        name: String,
        is_current: bool,
    },
    BranchSection {
        kind: BranchSectionKind,
        url: Option<String>,
    },
    RemoteBranch {
        name: String,
    },
    Tag {
        name: String,
    },
    File {
        path: String,
        is_staged: bool,
        is_unstaged: bool,
        is_untracked: bool,
        is_conflict: bool,
    },
    SavedFileFilters {
        current: crate::foundation::settings::SavedFileFilter,
    },
    CommitFile {
        commit_hash: String,
        path: String,
        file_idx: usize,
    },
    Commit {
        hash: String,
        short_hash: String,
        subject: String,
    },
    Stash {
        selector: String,
        message: String,
    },
    BlameLine {
        path: String,
        commit_hash: String,
        short_hash: String,
        summary: String,
        previous_commit: Option<String>,
    },
}

#[derive(Debug, Clone)]
pub struct ContextMenuState {
    pub target: ContextMenuTarget,
    pub position: Point<Pixels>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloneStep {
    Repository,
    Selection,
    LocalDirectory,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloneWizardState {
    pub step: CloneStep,
    pub url: String,
    pub branch: String,
    pub branch_picker_open: bool,
    pub probed_url: String,
    pub probe_request: Option<uuid::Uuid>,
    pub default_branch: Option<String>,
    pub discovered_branches: Vec<String>,
    pub probe_status: Option<(bool, String)>,
    pub fetch_all_heads_and_tags: bool,
    pub include_submodules: bool,
    pub shallow_clone: bool,
    pub shallow_depth: String,
    pub partial_clone: bool,
    pub partial_blob_limit: String,
    pub parent_dir: String,
    pub dir_name: String,
    pub dir_name_auto: bool,
    pub target_group: String,
}

impl Default for CloneWizardState {
    fn default() -> Self {
        Self {
            step: CloneStep::Repository,
            url: String::new(),
            branch: String::new(),
            branch_picker_open: false,
            probed_url: String::new(),
            probe_request: None,
            default_branch: None,
            discovered_branches: Vec::new(),
            probe_status: None,
            fetch_all_heads_and_tags: true,
            include_submodules: true,
            shallow_clone: false,
            shallow_depth: "10".to_string(),
            partial_clone: false,
            partial_blob_limit: "10m".to_string(),
            parent_dir: String::new(),
            dir_name: String::new(),
            dir_name_auto: true,
            target_group: "Repositories".to_string(),
        }
    }
}

impl CloneWizardState {
    pub fn resolved_destination(&self) -> PathBuf {
        let parent = self.parent_dir.trim();
        let name = self.dir_name.trim();
        if parent.is_empty() {
            PathBuf::from(name)
        } else if name.is_empty() {
            PathBuf::from(parent)
        } else {
            PathBuf::from(parent).join(name)
        }
    }
}
