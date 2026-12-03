use super::{
    FullRefreshSnapshot, JOURNAL_PAGE_SIZE, JOURNAL_ROW_HEIGHT, LOG_PAGE_SIZE, RepoTabState,
    compute_file_diff, compute_status_counts,
};
use gpui_kit::{px, size};
use pathfinder_core::Perspective;
use pathfinder_git::{DiffOptions, DiffScope, GitRepository, LogQuery, compute_commit_graph};
use std::rc::Rc;

impl RepoTabState {
    /// Computes a lightweight, perspective-aware background refresh snapshot.
    /// Never runs `git rev-list --count --all`, `reflog`, `submodule`, `worktree`, or
    /// `git-flow` on routine refreshes, and skips commit-log queries completely while in
    /// the Working Tree perspective.
    #[allow(clippy::too_many_arguments)]
    pub fn compute_refresh_snapshot(
        repo: GitRepository,
        perspective: Perspective,
        include_unchanged: bool,
        include_ignored: bool,
        include_assume_unchanged: bool,
        include_skipped: bool,
        load_full_dir_tree: bool,
        diff_opts: DiffOptions,
        mut log_query: LogQuery,
        log_page_offset: usize,
        first_parent: bool,
        journal_limit: usize,
        selected_file: Option<String>,
        current_scope: DiffScope,
    ) -> FullRefreshSnapshot {
        let is_wt_like = matches!(perspective, Perspective::WorkingTree | Perspective::Review);
        let needs_log = !is_wt_like;
        let needs_diff = perspective != Perspective::LogGraph;
        let journal_count = journal_limit.max(JOURNAL_PAGE_SIZE);
        log_query.first_parent = first_parent;
        log_query.skip = log_page_offset;

        let (
            (status, dir_tree, full_loaded),
            branches,
            tags,
            remotes,
            stashes,
            journal,
            log_page,
            diff_update,
        ) = std::thread::scope(|s| {
            let h_status = s.spawn(|| {
                match repo.status_with_filters(
                    include_unchanged,
                    include_ignored,
                    include_assume_unchanged,
                    include_skipped,
                ) {
                    Ok(st) => {
                        let (tree, full) = if load_full_dir_tree {
                            (repo.directory_tree(&st).ok(), true)
                        } else {
                            (Some(repo.directory_tree_fast(&st)), false)
                        };
                        (Some(st), tree, full)
                    }
                    Err(_) => (None, None, false),
                }
            });
            let h_br = s.spawn(|| repo.list_branches().unwrap_or_default());
            let h_tag = s.spawn(|| repo.list_tags().unwrap_or_default());
            let h_rem = s.spawn(|| repo.list_remotes().unwrap_or_default());
            let h_st = s.spawn(|| repo.list_stashes().unwrap_or_default());
            let h_j = s.spawn(|| {
                if is_wt_like {
                    Some(
                        repo.journal_page(0, journal_count)
                            .unwrap_or_else(|_| (Vec::new(), false)),
                    )
                } else {
                    None
                }
            });
            let h_log = s.spawn(|| {
                if !needs_log {
                    return None;
                }
                let (commits, has_more) = repo
                    .log_page(&log_query, LOG_PAGE_SIZE)
                    .unwrap_or_else(|_| (Vec::new(), false));
                let graph = compute_commit_graph(commits.clone());
                Some((log_page_offset, commits, graph, has_more))
            });
            let h_diff = s.spawn(|| {
                if !needs_diff {
                    return None;
                }
                let eol = selected_file
                    .as_deref()
                    .and_then(|f| repo.detect_file_eol(f));
                let (scope, diffs) = compute_file_diff(
                    &repo,
                    selected_file.as_deref(),
                    current_scope.clone(),
                    &diff_opts,
                );
                Some((scope, diffs, eol))
            });

            (
                h_status.join().unwrap_or((None, None, false)),
                h_br.join().unwrap_or_default(),
                h_tag.join().unwrap_or_default(),
                h_rem.join().unwrap_or_default(),
                h_st.join().unwrap_or_default(),
                h_j.join().ok().flatten(),
                h_log.join().ok().flatten(),
                h_diff.join().ok().flatten(),
            )
        });

        FullRefreshSnapshot {
            status,
            dir_tree,
            dir_tree_full_loaded: full_loaded,
            branches,
            tags,
            remotes,
            stashes,
            journal,
            log_page,
            diff_update,
        }
    }

    pub fn apply_refresh(&mut self, snap: FullRefreshSnapshot) {
        if let Some(st) = snap.status {
            self.status_counts = compute_status_counts(&st);
            self.status = st;
            self.status_revision = self.status_revision.wrapping_add(1);
            self.filtered_files_cache = None;
        }
        if let Some(tree) = snap.dir_tree {
            self.dir_tree = Rc::new(tree);
            self.dir_tree_full_loaded = snap.dir_tree_full_loaded;
        }
        self.branches = Rc::new(snap.branches);
        self.tags = Rc::new(snap.tags);
        self.branches_revision = self.branches_revision.wrapping_add(1);
        self.filtered_branches_cache = None;
        self.remotes = snap.remotes;
        self.stashes = Rc::new(snap.stashes);
        if let Some((rows, has_more)) = snap.journal {
            self.journal_row_sizes =
                Rc::new(vec![size(px(0.0), px(JOURNAL_ROW_HEIGHT)); rows.len()]);
            self.journal = Rc::new(rows);
            self.journal_has_more = has_more;
            self.journal_loading_more = false;
        }
        if let Some((offset, commits, graph, has_more)) = snap.log_page {
            self.set_log_page(offset, commits, graph, has_more);
        }
        if self.previewing_stash.is_none()
            && let Some((scope, diffs, eol)) = snap.diff_update
        {
            self.diff_scope = scope;
            self.current_diffs = Rc::new(diffs);
            self.current_file_eol = eol;
        }
        self.log_loading_more = false;
    }
}
