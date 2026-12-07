mod branch_tree;
mod cache;
mod lifecycle;
mod load;
mod refresh;
mod snapshots;

pub use snapshots::{
    BranchListRow, BranchSectionKind, CommitDetailSnapshot, FastRepoLoadSnapshot,
    FilteredBranchesResult, FullRefreshSnapshot, compute_file_diff, load_commit_detail,
};

use crate::state::types::{
    ActiveSpecialView, BranchesTab, FileSortColumn, LogRefScope, RightLowerTab, WorkflowNavTab,
};
use gpui_kit::component::VirtualListScrollHandle;
use gpui_kit::{Pixels, Size};
use pathfinder_git::{
    BranchInfo, CommitEntry, CommitFileChange, CommitSignatureInfo, DiffScope, DirectoryNode,
    FileDiff, GitFlowConfig, GitRepository, GraphRow, ReflogEntry, RemoteInfo, RepoStatusSnapshot,
    RepoWatcher, StashEntry, SubmoduleInfo, TagInfo, WorktreeInfo,
};
use snapshots::{FilteredBranchesCache, FilteredFilesCache};
use std::collections::HashSet;
use std::rc::Rc;

/// Fixed commit page window size for dynamic paging in Log Graph and Workflow.
/// Always keeps at most 100 commits rendered and resident in memory at a time.
pub const LOG_PAGE_SIZE: usize = 100;
/// Initial commit page size (matches `LOG_PAGE_SIZE`).
pub const LOG_PAGE_INITIAL: usize = LOG_PAGE_SIZE;
/// Step size when paging forward or backward (matches `LOG_PAGE_SIZE`).
pub const LOG_PAGE_STEP: usize = LOG_PAGE_SIZE;
/// Page size for incremental infinite-scroll loading in the History/Journal pane.
pub const JOURNAL_PAGE_SIZE: usize = 30;
/// Fixed pixel height of each virtualized commit row in the History/Journal pane.
pub const JOURNAL_ROW_HEIGHT: f32 = 24.0;
/// Fixed pixel height of each virtualized commit row in Log Graph.
pub const LOG_ROW_HEIGHT: f32 = 26.0;
/// Fixed pixel height of the pinned Local Changes row in Workflow Graph.
pub const WORKFLOW_WT_ROW_HEIGHT: f32 = 28.0;
/// Fixed pixel height of each virtualized commit row in Workflow Graph.
pub const WORKFLOW_ROW_HEIGHT: f32 = 25.0;
/// Fixed pixel height of each virtualized file row in the Files table.
pub const FILE_ROW_HEIGHT: f32 = 24.0;
/// Fixed pixel height of each virtualized row in the Branches & Tags pane.
pub const BRANCH_ROW_HEIGHT: f32 = 24.0;
/// Fixed pixel height of each virtualized file row in the Blame file selector.
pub const BLAME_FILE_ROW_HEIGHT: f32 = 23.0;
/// Fixed pixel height of each virtualized hunk header row in the Diff viewer.
pub const DIFF_HUNK_HEIGHT: f32 = 26.0;
/// Fixed pixel height of each virtualized code line row in the Diff viewer.
pub const DIFF_LINE_HEIGHT: f32 = 19.0;

pub(super) fn compute_status_counts(status: &RepoStatusSnapshot) -> (usize, usize, usize, usize) {
    let mut staged = 0usize;
    let mut unstaged = 0usize;
    let mut untracked = 0usize;
    let mut conflicts = 0usize;
    for e in &status.entries {
        if e.is_conflict {
            conflicts += 1;
        }
        if e.is_staged() {
            staged += 1;
        }
        if e.is_untracked() {
            untracked += 1;
        } else if e.is_unstaged() {
            unstaged += 1;
        }
    }
    (staged, unstaged, untracked, conflicts)
}

pub struct RepoTabState {
    pub repo: GitRepository,
    pub status: RepoStatusSnapshot,
    pub status_revision: u64,
    /// Cached `(staged, unstaged, untracked, conflicts)` counts for O(1) per-frame chrome rendering.
    pub status_counts: (usize, usize, usize, usize),
    pub dir_tree: Rc<DirectoryNode>,
    pub dir_tree_full_loaded: bool,
    pub selected_dir: Option<String>,
    pub expanded_dirs: HashSet<String>,
    pub selected_files: Vec<String>,
    pub file_sort: FileSortColumn,
    pub file_sort_asc: bool,
    pub files_scroll_handle: VirtualListScrollHandle,
    filtered_files_cache: Option<FilteredFilesCache>,
    pub diff_scope: DiffScope,
    pub current_diffs: Rc<Vec<FileDiff>>,
    pub current_file_eol: Option<&'static str>,
    pub diff_scroll_handle: VirtualListScrollHandle,
    pub pending_diff_scroll:
        std::rc::Rc<std::cell::Cell<Option<crate::ui::views::split_diff::PendingSplitScroll>>>,
    pub previewing_stash: Option<String>,
    pub selected_stash_diffs: Rc<Vec<FileDiff>>,
    pub selected_diff_lines: HashSet<(usize, usize)>,
    pub commit_checked_files: HashSet<String>,
    pub branches: Rc<Vec<BranchInfo>>,
    pub tags: Rc<Vec<TagInfo>>,
    pub branches_revision: u64,
    pub branches_tab: BranchesTab,
    pub branches_local_expanded: bool,
    pub branches_collapsed_remotes: HashSet<String>,
    pub branches_collapsed_folders: HashSet<String>,
    pub branches_tags_expanded: bool,
    pub branches_scroll_handle: VirtualListScrollHandle,
    filtered_branches_cache: Option<FilteredBranchesCache>,
    pub selected_branch: Option<String>,
    pub selected_tag: Option<String>,
    pub remotes: Vec<RemoteInfo>,
    pub stashes: Rc<Vec<StashEntry>>,
    pub reflog_entries: Rc<Vec<ReflogEntry>>,
    pub submodules: Vec<SubmoduleInfo>,
    pub worktrees: Vec<WorktreeInfo>,
    pub git_flow_cfg: Option<GitFlowConfig>,
    pub journal: Rc<Vec<GraphRow>>,
    pub journal_row_sizes: Rc<Vec<Size<Pixels>>>,
    pub journal_has_more: bool,
    pub journal_loading_more: bool,
    pub journal_scroll_handle: VirtualListScrollHandle,
    /// Active fixed-size page of commits (strictly `<= LOG_PAGE_SIZE` = 100 entries).
    pub log_commits: Vec<CommitEntry>,
    pub log_graph: Vec<GraphRow>,
    pub log_row_sizes: Rc<Vec<Size<Pixels>>>,
    /// Zero-based skip offset of the current 100-commit page (0, 100, 200, ...).
    pub log_page_offset: usize,
    pub log_loaded: bool,
    pub log_total_count: Option<usize>,
    pub log_has_more: bool,
    pub log_loading_more: bool,
    pub log_scroll_handle: VirtualListScrollHandle,
    pub workflow_graph_row_sizes: Rc<Vec<Size<Pixels>>>,
    pub workflow_graph_scroll_handle: VirtualListScrollHandle,
    pub log_first_parent: bool,
    pub log_date_order: bool,
    pub log_ref_scope: LogRefScope,
    pub log_checked_refs: Vec<String>,
    pub selected_commit_hash: Option<String>,
    pub selected_commit_hashes: Vec<String>,
    pub commit_selection_anchor: Option<String>,
    pub loading_commit_hash: Option<String>,
    pub selected_commit_sig: Option<CommitSignatureInfo>,
    pub selected_commit_note: Option<String>,
    pub selected_commit_files: Rc<Vec<CommitFileChange>>,
    pub selected_commit_diffs: Rc<Vec<FileDiff>>,
    pub selected_commit_overview_ruler: Rc<crate::ui::views::overview_ruler::OverviewRulerModel>,
    pub selected_commit_file_idx: usize,
    pub commit_diff_scroll_handle: VirtualListScrollHandle,
    pub pending_commit_diff_scroll:
        Rc<std::cell::Cell<Option<crate::ui::views::split_diff::PendingSplitScroll>>>,
    pub workflow_nav_tab: WorkflowNavTab,
    pub workflow_show_working_tree: bool,
    pub right_lower_tab: RightLowerTab,
    pub commit_amend: bool,
    pub commit_signoff: bool,
    pub commit_no_verify: bool,
    pub commit_gpg_sign: bool,
    pub special_view: ActiveSpecialView,
    pub watcher: Option<RepoWatcher>,
}
