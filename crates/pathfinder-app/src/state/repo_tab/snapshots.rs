use crate::state::types::{FileSortColumn, FilesStatusFilter};
use gpui_kit::{Pixels, Size};
use pathfinder_core::{ChangesScope, FileFilterSettings, FilenameMatchMode};
use pathfinder_git::{
    BranchInfo, CommitEntry, CommitFileChange, CommitSignatureInfo, DiffOptions, DiffScope,
    DirectoryNode, FileDiff, FileStatusEntry, GitFlowConfig, GitRepository, GraphRow, RemoteInfo,
    RepoStatusSnapshot, RepoWatcher, StashEntry, TagInfo,
};
use std::rc::Rc;

/// Cached result tuple returned by `RepoTabState::get_filtered_branches`:
/// `(visible_tree_rows, row_sizes, (local_count, remote_count, tags_count))`.
pub type FilteredBranchesResult = (
    Rc<Vec<BranchListRow>>,
    Rc<Vec<Size<Pixels>>>,
    (usize, usize, usize),
);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BranchSectionKind {
    Local,
    Remote(String),
    Tags,
}

#[derive(Debug, Clone)]
pub enum BranchListRow {
    Head {
        short_hash: String,
    },
    SectionHeader {
        kind: BranchSectionKind,
        label: String,
        subtitle: Option<String>,
        count: usize,
        expanded: bool,
    },
    Folder {
        key: String,
        label: String,
        depth: usize,
        expanded: bool,
    },
    LocalBranch {
        name: String,
        display_name: String,
        depth: usize,
        is_current: bool,
        upstream: Option<String>,
        ahead: usize,
        behind: usize,
    },
    RemoteBranch {
        name: String,
        display_name: String,
        depth: usize,
    },
    Tag {
        name: String,
        display_name: String,
        depth: usize,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct FilteredFilesCacheKey {
    pub status_revision: u64,
    pub selected_dir: Option<String>,
    pub filters: FileFilterSettings,
    pub changes_scope: ChangesScope,
    pub group_directories: bool,
    pub status_filter: FilesStatusFilter,
    pub search: String,
    pub use_regex: bool,
    pub match_mode: FilenameMatchMode,
    pub sort_col: FileSortColumn,
    pub sort_asc: bool,
}

pub(super) struct FilteredFilesCache {
    pub key: FilteredFilesCacheKey,
    pub files: Rc<Vec<FileStatusEntry>>,
    pub row_sizes: Rc<Vec<Size<Pixels>>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct FilteredBranchesCacheKey {
    pub branches_revision: u64,
    pub include_head: bool,
    pub local_expanded: bool,
    pub tags_expanded: bool,
    pub expanded_remotes: Vec<String>,
    pub expanded_folders: Vec<String>,
    pub filter: String,
    pub locale_code: String,
}

pub(super) struct FilteredBranchesCache {
    pub key: FilteredBranchesCacheKey,
    pub rows: Rc<Vec<BranchListRow>>,
    pub row_sizes: Rc<Vec<Size<Pixels>>>,
    pub counts: (usize, usize, usize),
}

/// Phase-1 snapshot loaded completely off the UI thread (including `RepoWatcher` setup)
/// so opening even very large repositories never blocks the GPUI main thread.
pub struct FastRepoLoadSnapshot {
    pub repo: GitRepository,
    pub status: RepoStatusSnapshot,
    pub dir_tree: DirectoryNode,
    pub dir_tree_full_loaded: bool,
    pub branches: Vec<BranchInfo>,
    pub tags: Vec<TagInfo>,
    pub remotes: Vec<RemoteInfo>,
    pub stashes: Vec<StashEntry>,
    pub git_flow_cfg: Option<GitFlowConfig>,
    pub journal: Vec<GraphRow>,
    pub journal_has_more: bool,
    pub watcher: Option<RepoWatcher>,
}

/// Perspective-aware background refresh snapshot applied atomically to a `RepoTabState`.
/// Only fetches data needed by the active perspective, avoiding expensive background
/// scans (`rev-list --count --all`, `reflog`, `submodule`, `worktree`, `git-flow`).
pub struct FullRefreshSnapshot {
    pub status: Option<RepoStatusSnapshot>,
    pub dir_tree: Option<DirectoryNode>,
    pub dir_tree_full_loaded: bool,
    pub branches: Vec<BranchInfo>,
    pub tags: Vec<TagInfo>,
    pub remotes: Vec<RemoteInfo>,
    pub stashes: Vec<StashEntry>,
    pub journal: Option<(Vec<GraphRow>, bool)>,
    pub log_page: Option<(usize, Vec<CommitEntry>, Vec<GraphRow>, bool)>,
    pub diff_update: Option<(DiffScope, Vec<FileDiff>, Option<&'static str>)>,
}

/// Asynchronous detail payload for a selected commit.
pub struct CommitDetailSnapshot {
    pub hash: String,
    pub sig: Option<CommitSignatureInfo>,
    pub note: Option<String>,
    pub files: Vec<CommitFileChange>,
    pub diffs: Vec<FileDiff>,
}

/// Pure background helper to compute the diff for a file, falling back symmetrically
/// between `WorkingTreeVsIndex` and `IndexVsHead` when a file only has changes in the other scope.
pub fn compute_file_diff(
    repo: &GitRepository,
    file: Option<&str>,
    requested_scope: DiffScope,
    diff_opts: &DiffOptions,
) -> (DiffScope, Vec<FileDiff>) {
    let Some(first) = file else {
        return (requested_scope, Vec::new());
    };
    let diffs = repo
        .diff(&requested_scope, Some(first), diff_opts)
        .unwrap_or_default();
    if diffs.is_empty() {
        let fallback = match requested_scope {
            DiffScope::WorkingTreeVsIndex => Some(DiffScope::IndexVsHead),
            DiffScope::IndexVsHead => Some(DiffScope::WorkingTreeVsIndex),
            _ => None,
        };
        if let Some(fb_scope) = fallback {
            let fb_diffs = repo
                .diff(&fb_scope, Some(first), diff_opts)
                .unwrap_or_default();
            if !fb_diffs.is_empty() {
                return (fb_scope, fb_diffs);
            }
        }
    }
    (requested_scope, diffs)
}

/// Pure background helper to load GPG signature, note, changed file list, and
/// the first changed file's diff for a commit (handles multi-thousand-file commits cleanly).
pub fn load_commit_detail(
    repo: &GitRepository,
    hash: &str,
    diff_opts: &DiffOptions,
) -> CommitDetailSnapshot {
    let (sig, note, files) = std::thread::scope(|s| {
        let h_sig = s.spawn(|| repo.commit_signature(hash).ok());
        let h_note = s.spawn(|| repo.get_note(hash, None).ok().flatten());
        let h_files = s.spawn(|| repo.commit_changed_files(hash).unwrap_or_default());
        (
            h_sig.join().unwrap_or(None),
            h_note.join().unwrap_or(None),
            h_files.join().unwrap_or_default(),
        )
    });
    let first_path = files.first().map(|f| f.path.as_str());
    let diffs = if let Some(path) = first_path {
        repo.diff(&DiffScope::Commit(hash.to_string()), Some(path), diff_opts)
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    CommitDetailSnapshot {
        hash: hash.to_string(),
        sig,
        note,
        files,
        diffs,
    }
}
