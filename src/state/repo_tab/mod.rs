pub(crate) mod agents;
pub(crate) mod agents_tree;
mod branch_tree;
mod cache;
pub(crate) mod diff_cache;
mod lifecycle;
mod load;
mod refresh;
mod snapshots;
mod tag_groups;

pub use snapshots::{
    BranchListRow, BranchSectionKind, CommitDetailSnapshot, FastRepoLoadSnapshot, FilteredBranchesResult,
    FullRefreshSnapshot, compute_file_diff, load_commit_detail,
};

use crate::git::{
    BranchInfo, CommitEntry, CommitFileChange, CommitSignatureInfo, DiffScope, DirectoryNode, FileDiff,
    GitFlowConfig, GitRepository, GraphRow, ReflogEntry, RemoteInfo, RepoStatusSnapshot, RepoWatcher, StashEntry,
    SubmoduleInfo, TagInfo, WorktreeInfo,
};
use crate::state::types::{ActiveSpecialView, FileSortColumn, LogRefScope, RightLowerTab, WorkflowNavTab};
use gpui_kit::component::VirtualListScrollHandle;
use gpui_kit::{Pixels, Size};
use snapshots::{FilteredBranchesCache, FilteredFilesCache};
use std::collections::HashSet;
use std::rc::Rc;

pub const LOG_PAGE_SIZE: usize = 100;

pub const LOG_PAGE_INITIAL: usize = LOG_PAGE_SIZE;

pub const LOG_PAGE_STEP: usize = LOG_PAGE_SIZE;

pub const JOURNAL_PAGE_SIZE: usize = 30;

pub const JOURNAL_ROW_HEIGHT: f32 = 20.0;

pub const LOG_ROW_HEIGHT: f32 = 22.0;

pub const WORKFLOW_WT_ROW_HEIGHT: f32 = 24.0;

pub const WORKFLOW_ROW_HEIGHT: f32 = LOG_ROW_HEIGHT;

pub const FILE_ROW_HEIGHT: f32 = 20.0;

pub const BRANCH_ROW_HEIGHT: f32 = 20.0;

pub const BLAME_FILE_ROW_HEIGHT: f32 = 20.0;

pub const DIFF_HUNK_HEIGHT: f32 = 22.0;

pub const DIFF_LINE_HEIGHT: f32 = 15.0;

pub const DIFF_CODE_LINE_HEIGHT: f32 = 14.0;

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

pub(crate) struct JournalComparison {
    pub(crate) full_ref: String,
    pub(crate) name: String,
    pub(crate) commits: Vec<CommitEntry>,
    pub(crate) loading: bool,
}

pub struct RepoTabState {
    pub(crate) session_id: uuid::Uuid,
    pub(crate) needs_refresh: bool,
    pub(crate) tree_request: u64,
    pub(crate) reflog_request: u64,
    pub(crate) compare_request: u64,
    pub(crate) journal_comparison_request: u64,
    pub(crate) editor_request: u64,
    pub inconsistent_submodules: bool,
    pub comment_marker: String,
    pub repo: GitRepository,
    pub status: RepoStatusSnapshot,
    pub status_revision: u64,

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
    pub diff_scope_explicit: bool,
    pub diff_loading: bool,
    pub current_diffs: Rc<Vec<FileDiff>>,
    pub current_file_eol: Option<&'static str>,
    pub(crate) move_preview: diff_cache::MovePreview,
    pub(crate) diff_cache: diff_cache::DiffPrefetchCache,
    pub diff_scroll_handle: VirtualListScrollHandle,
    pub pending_diff_scroll:
        std::rc::Rc<std::cell::Cell<Option<crate::ui::views::split_diff::PendingSplitScroll>>>,
    pub previewing_stash: Option<String>,
    pub selected_stash_diffs: Rc<Vec<FileDiff>>,
    pub selected_diff_lines: HashSet<(usize, usize)>,
    pub commit_checked_files: HashSet<String>,
    pub branches: Rc<Vec<BranchInfo>>,
    pub tags: Rc<Vec<TagInfo>>,
    tag_groups: tag_groups::TagGroups,
    pub branches_revision: u64,
    pub branches_local_expanded: bool,
    pub branches_expanded_remotes: HashSet<String>,
    pub branches_expanded_folders: HashSet<String>,
    pub branches_tags_expanded: bool,
    pub branches_scroll_handle: VirtualListScrollHandle,
    filtered_branches_cache: Option<FilteredBranchesCache>,
    pub selected_branch: Option<String>,
    pub selected_tag: Option<String>,
    pub remotes: Vec<RemoteInfo>,
    pub stashes: Rc<Vec<StashEntry>>,
    pub stashes_scroll_handle: VirtualListScrollHandle,
    pub reflog_entries: Rc<Vec<ReflogEntry>>,
    pub submodules: Vec<SubmoduleInfo>,
    pub worktrees: Vec<WorktreeInfo>,
    pub(crate) checked_worktrees: Option<HashSet<std::path::PathBuf>>,
    pub(crate) collapsed_worktree_folders: HashSet<String>,
    pub(crate) worktree_summaries:
        std::collections::HashMap<std::path::PathBuf, crate::git::WorktreeStatusSummary>,
    pub(crate) worktrees_expanded: bool,
    pub git_flow_cfg: Option<GitFlowConfig>,
    pub journal: Rc<Vec<GraphRow>>,
    pub journal_row_sizes: Rc<Vec<Size<Pixels>>>,
    pub journal_has_more: bool,
    pub journal_loading_more: bool,
    pub journal_scroll_handle: VirtualListScrollHandle,
    pub(crate) journal_comparison: Option<JournalComparison>,

    pub log_commits: Vec<CommitEntry>,
    pub log_graph: Vec<GraphRow>,
    pub log_row_sizes: Rc<Vec<Size<Pixels>>>,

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
    pub commit_diff_loading: bool,
    pub selected_commit_sig: Option<CommitSignatureInfo>,
    pub selected_commit_note: Option<String>,
    pub selected_commit_files: Rc<Vec<CommitFileChange>>,
    pub selected_commit_diffs: Rc<Vec<FileDiff>>,
    pub selected_commit_overview_ruler: Rc<crate::ui::views::overview_ruler::OverviewRulerModel>,
    pub selected_commit_file_idx: usize,
    pub commit_diff_scroll_handle: VirtualListScrollHandle,
    pub pending_commit_diff_scroll: Rc<std::cell::Cell<Option<crate::ui::views::split_diff::PendingSplitScroll>>>,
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
