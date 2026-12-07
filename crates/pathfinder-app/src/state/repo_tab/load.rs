use super::{
    FastRepoLoadSnapshot, JOURNAL_PAGE_SIZE, JOURNAL_ROW_HEIGHT, RepoTabState,
    WORKFLOW_WT_ROW_HEIGHT, compute_status_counts,
};
use crate::state::types::{
    ActiveSpecialView, BranchesTab, FileSortColumn, LogRefScope, RightLowerTab, WorkflowNavTab,
};
use gpui_kit::component::VirtualListScrollHandle;
use gpui_kit::{px, size};
use pathfinder_git::{DiffScope, GitRepository, RepoWatcher};
use std::collections::HashSet;
use std::rc::Rc;
use std::time::Duration;

impl RepoTabState {
    /// Lightweight Phase-1 repository load executed completely off the UI thread.
    /// Uses `--no-optional-locks`, `--ignored=no` when ignored files are hidden,
    /// skips `git ls-files` while the directory tree is collapsed, starts the
    /// filesystem watcher off-thread, and avoids scanning full commit history.
    pub fn load_fast(
        repo: GitRepository,
        include_unchanged: bool,
        include_ignored: bool,
    ) -> pathfinder_git::GitResult<FastRepoLoadSnapshot> {
        let (
            status_res,
            branches,
            tags,
            remotes,
            stashes,
            git_flow_cfg,
            (journal, journal_has_more),
            watcher,
        ) = std::thread::scope(|s| {
            let h_status = s.spawn(|| {
                let st = repo.status_with_options(include_unchanged, include_ignored)?;
                let tree = repo.directory_tree_fast(&st);
                Ok::<_, pathfinder_git::GitError>((st, tree))
            });
            let h_branches = s.spawn(|| repo.list_branches().unwrap_or_default());
            let h_tags = s.spawn(|| repo.list_tags().unwrap_or_default());
            let h_remotes = s.spawn(|| repo.list_remotes().unwrap_or_default());
            let h_stashes = s.spawn(|| repo.list_stashes().unwrap_or_default());
            let h_gf = s.spawn(|| repo.git_flow_config().ok().flatten());
            let h_journal = s.spawn(|| {
                repo.journal_page(0, JOURNAL_PAGE_SIZE)
                    .unwrap_or_else(|_| (Vec::new(), false))
            });
            let h_watch =
                s.spawn(|| RepoWatcher::watch(repo.root(), Duration::from_millis(1_200)).ok());
            (
                h_status.join().unwrap_or_else(|_| {
                    Err(pathfinder_git::GitError::Io(std::io::Error::other(
                        "status worker panicked",
                    )))
                }),
                h_branches.join().unwrap_or_default(),
                h_tags.join().unwrap_or_default(),
                h_remotes.join().unwrap_or_default(),
                h_stashes.join().unwrap_or_default(),
                h_gf.join().ok().flatten(),
                h_journal.join().unwrap_or_else(|_| (Vec::new(), false)),
                h_watch.join().ok().flatten(),
            )
        });
        let (status, dir_tree) = status_res?;

        Ok(FastRepoLoadSnapshot {
            repo,
            status,
            dir_tree,
            dir_tree_full_loaded: false,
            branches,
            tags,
            remotes,
            stashes,
            git_flow_cfg,
            journal,
            journal_has_more,
            watcher,
        })
    }

    /// Builds a `RepoTabState` instantaneously on the UI thread (zero I/O, zero syscalls).
    pub fn from_fast_snapshot(snap: FastRepoLoadSnapshot) -> Self {
        let mut expanded_dirs = HashSet::new();
        expanded_dirs.insert(String::new());

        let status_counts = compute_status_counts(&snap.status);
        let selected_files = snap
            .status
            .entries
            .iter()
            .find(|e| !e.is_unchanged())
            .map(|e| vec![e.path.clone()])
            .unwrap_or_default();

        let mut tab = Self {
            repo: snap.repo,
            status: snap.status,
            status_revision: 1,
            status_counts,
            dir_tree: Rc::new(snap.dir_tree),
            dir_tree_full_loaded: snap.dir_tree_full_loaded,
            selected_dir: None,
            expanded_dirs,
            selected_files,
            file_sort: FileSortColumn::Directory,
            file_sort_asc: true,
            files_scroll_handle: VirtualListScrollHandle::new(),
            filtered_files_cache: None,
            diff_scope: DiffScope::WorkingTreeVsIndex,
            current_diffs: Rc::new(Vec::new()),
            current_file_eol: None,
            diff_scroll_handle: VirtualListScrollHandle::new(),
            pending_diff_scroll: std::rc::Rc::new(std::cell::Cell::new(None)),
            previewing_stash: None,
            selected_stash_diffs: Rc::new(Vec::new()),
            selected_diff_lines: HashSet::new(),
            commit_checked_files: HashSet::new(),
            branches: Rc::new(snap.branches),
            tags: Rc::new(snap.tags),
            branches_revision: 1,
            branches_tab: BranchesTab::Local,
            branches_local_expanded: true,
            branches_collapsed_remotes: HashSet::new(),
            branches_collapsed_folders: HashSet::new(),
            branches_tags_expanded: false,
            branches_scroll_handle: VirtualListScrollHandle::new(),
            filtered_branches_cache: None,
            selected_branch: None,
            selected_tag: None,
            remotes: snap.remotes,
            stashes: Rc::new(snap.stashes),
            reflog_entries: Rc::new(Vec::new()),
            submodules: Vec::new(),
            worktrees: Vec::new(),
            git_flow_cfg: snap.git_flow_cfg,
            journal_row_sizes: Rc::new(vec![
                size(px(0.0), px(JOURNAL_ROW_HEIGHT));
                snap.journal.len()
            ]),
            journal: Rc::new(snap.journal),
            journal_has_more: snap.journal_has_more,
            journal_loading_more: false,
            journal_scroll_handle: VirtualListScrollHandle::new(),
            log_commits: Vec::new(),
            log_graph: Vec::new(),
            log_row_sizes: Rc::new(Vec::new()),
            log_page_offset: 0,
            log_loaded: false,
            log_total_count: None,
            log_has_more: false,
            log_loading_more: false,
            log_scroll_handle: VirtualListScrollHandle::new(),
            workflow_graph_row_sizes: Rc::new(vec![size(px(0.0), px(WORKFLOW_WT_ROW_HEIGHT))]),
            workflow_graph_scroll_handle: VirtualListScrollHandle::new(),
            log_first_parent: false,
            log_date_order: false,
            log_ref_scope: LogRefScope::AllRefs,
            log_checked_refs: Vec::new(),
            selected_commit_hash: None,
            selected_commit_hashes: Vec::new(),
            commit_selection_anchor: None,
            loading_commit_hash: None,
            selected_commit_sig: None,
            selected_commit_note: None,
            selected_commit_files: Rc::new(Vec::new()),
            selected_commit_diffs: Rc::new(Vec::new()),
            selected_commit_overview_ruler: Rc::new(
                crate::ui::views::overview_ruler::OverviewRulerModel::default(),
            ),
            selected_commit_file_idx: 0,
            commit_diff_scroll_handle: VirtualListScrollHandle::new(),
            pending_commit_diff_scroll: Rc::new(std::cell::Cell::new(None)),
            workflow_nav_tab: WorkflowNavTab::Branches,
            workflow_show_working_tree: true,
            right_lower_tab: RightLowerTab::Journal,
            commit_amend: false,
            commit_signoff: false,
            commit_no_verify: false,
            commit_gpg_sign: false,
            special_view: ActiveSpecialView::None,
            watcher: snap.watcher,
        };
        tab.rebuild_virtual_sizes();
        tab
    }
}
