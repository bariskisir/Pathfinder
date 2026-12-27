use super::{
    FastRepoLoadSnapshot, JOURNAL_PAGE_SIZE, JOURNAL_ROW_HEIGHT, RepoTabState, WORKFLOW_WT_ROW_HEIGHT,
    compute_status_counts,
};
use crate::git::{DiffScope, GitRepository, RepoWatcher};
use crate::state::types::{ActiveSpecialView, FileSortColumn, LogRefScope, RightLowerTab, WorkflowNavTab};
use gpui_kit::component::VirtualListScrollHandle;
use gpui_kit::{px, size};
use std::collections::HashSet;
use std::rc::Rc;
use std::time::Duration;

impl RepoTabState {
    pub fn load_fast(
        repo: GitRepository,
        include_unchanged: bool,
        include_ignored: bool,
    ) -> crate::git::GitResult<FastRepoLoadSnapshot> {
        let (
            status_res,
            branches,
            (tags, tag_groups),
            remotes,
            stashes,
            git_flow_cfg,
            (journal, journal_has_more),
            watcher,
        ) = std::thread::scope(|s| {
            let h_status = s.spawn(|| {
                let st = repo.status_with_options(include_unchanged, include_ignored)?;
                let tree = repo.directory_tree_fast(&st);
                Ok::<_, crate::git::GitError>((st, tree))
            });
            let h_branches = s.spawn(|| repo.list_branches().unwrap_or_default());
            let h_tags = s.spawn(|| super::tag_groups::load_tags(&repo));
            let h_remotes = s.spawn(|| repo.list_remotes().unwrap_or_default());
            let h_stashes = s.spawn(|| repo.list_stashes().unwrap_or_default());
            let h_gf = s.spawn(|| repo.git_flow_config().ok().flatten());
            let h_journal =
                s.spawn(|| repo.journal_page(0, JOURNAL_PAGE_SIZE).unwrap_or_else(|_| (Vec::new(), false)));
            let h_watch = s.spawn(|| RepoWatcher::watch(repo.root(), Duration::from_millis(1_200)).ok());
            (
                h_status.join().unwrap_or_else(|_| {
                    Err(crate::git::GitError::Io(std::io::Error::other("status worker panicked")))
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
            inconsistent_submodules: repo.inconsistent_submodules(),
            comment_marker: repo
                .config_get("core.commentChar")
                .ok()
                .flatten()
                .filter(|s| !s.is_empty() && s != "auto")
                .unwrap_or_else(|| "#".into()),
            worktrees: repo.list_worktrees().unwrap_or_default(),
            repo,
            status,
            dir_tree,
            dir_tree_full_loaded: false,
            branches,
            tags,
            tag_groups,
            remotes,
            stashes,
            git_flow_cfg,
            journal,
            journal_has_more,
            watcher,
        })
    }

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
            inconsistent_submodules: snap.inconsistent_submodules,
            comment_marker: snap.comment_marker,
            session_id: uuid::Uuid::new_v4(),
            needs_refresh: false,
            tree_request: 0,
            reflog_request: 0,
            compare_request: 0,
            journal_comparison_request: 0,
            editor_request: 0,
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
            diff_scope_explicit: false,
            diff_loading: false,
            current_diffs: Rc::new(Vec::new()),
            current_file_eol: None,
            move_preview: Default::default(),
            diff_cache: super::diff_cache::DiffPrefetchCache::new(),
            diff_scroll_handle: VirtualListScrollHandle::new(),
            pending_diff_scroll: std::rc::Rc::new(std::cell::Cell::new(None)),
            previewing_stash: None,
            selected_stash_diffs: Rc::new(Vec::new()),
            selected_diff_lines: HashSet::new(),
            commit_checked_files: HashSet::new(),
            branches: Rc::new(snap.branches),
            tags: Rc::new(snap.tags),
            tag_groups: snap.tag_groups,
            branches_revision: 1,
            branches_local_expanded: true,
            branches_expanded_remotes: HashSet::new(),
            branches_expanded_folders: HashSet::new(),
            branches_tags_expanded: false,
            branches_scroll_handle: VirtualListScrollHandle::new(),
            filtered_branches_cache: None,
            selected_branch: None,
            selected_tag: None,
            remotes: snap.remotes,
            stashes: Rc::new(snap.stashes),
            stashes_scroll_handle: VirtualListScrollHandle::new(),
            reflog_entries: Rc::new(Vec::new()),
            submodules: Vec::new(),
            worktrees: snap.worktrees,
            worktrees_expanded: true,
            checked_worktrees: Default::default(),
            collapsed_worktree_folders: HashSet::new(),
            worktree_summaries: Default::default(),
            git_flow_cfg: snap.git_flow_cfg,
            journal_row_sizes: Rc::new(vec![size(px(0.0), px(JOURNAL_ROW_HEIGHT)); snap.journal.len()]),
            journal: Rc::new(snap.journal),
            journal_has_more: snap.journal_has_more,
            journal_loading_more: false,
            journal_scroll_handle: VirtualListScrollHandle::new(),
            journal_comparison: None,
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
            commit_diff_loading: false,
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
