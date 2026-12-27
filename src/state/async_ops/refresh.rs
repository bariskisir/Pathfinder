use crate::state::PathFinderApp;
use crate::state::diff_cache::WorkingTreeDiffKey;
use crate::state::repo_tab::RepoTabState;
use gpui_kit::{AsyncApp, Context, WeakEntity};
use std::rc::Rc;
use std::time::Instant;

impl PathFinderApp {
    pub fn refresh_active_repo(&mut self, cx: &mut Context<Self>) {
        self.refresh_active_repo_with_recount(true, cx);
    }

    pub fn refresh_active_repo_with_recount(&mut self, _recount_log: bool, cx: &mut Context<Self>) {
        let Some(tab) = self.active_tab() else {
            return;
        };
        let repo = tab
            .repo
            .clone()
            .with_rename_detection(self.settings.detect_renames, self.settings.detect_renames_untracked);
        let session = tab.session_id;
        let perspective = self.perspective;
        let include_unchanged = self.settings.file_filters.show_unchanged;
        let include_ignored = self.settings.file_filters.show_ignored;
        let include_assume = self.settings.file_filters.show_assume_unchanged;
        let include_skipped = self.settings.file_filters.show_skipped;
        let load_full_dir_tree = self.active_repo_dirs_expanded || tab.dir_tree_full_loaded;
        let diff_opts = self.diff_options();
        let mut log_query = self.current_log_query(cx);
        let checked = tab.checked_worktrees.clone();
        let log_generation = self.log_page_gen;
        let log_page_offset = tab.log_page_offset;
        let first_parent = tab.log_first_parent;
        let journal_limit = tab.journal.len().min(300);
        let selected_file = tab.selected_files.first().cloned();
        let current_scope = tab.diff_scope.clone();
        let allow_fallback = !tab.diff_scope_explicit;
        let diff_generation = self.diff_gen;

        let selected_file_cache = selected_file.clone();
        let current_scope_cache = current_scope.clone();
        self.refresh_gen = self.refresh_gen.wrapping_add(1);
        self.journal_load_gen = self.journal_load_gen.wrapping_add(1);
        let my_gen = self.refresh_gen;
        self.refresh_in_flight = true;

        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let (mut snap, worktrees, summaries, inconsistent) = cx
                .background_executor()
                .spawn(async move {
                    let worktrees = if perspective == crate::foundation::Perspective::Agents {
                        crate::state::repo_tab::agents::load_worktree_filter(
                            &repo,
                            checked.as_ref(),
                            &mut log_query,
                        )
                    } else {
                        repo.list_worktrees()
                    };
                    let summaries = if perspective == crate::foundation::Perspective::Agents
                        && let Ok(ref trees) = worktrees
                    {
                        crate::state::repo_tab::agents::load_worktree_summaries(&repo, trees)
                    } else {
                        Default::default()
                    };
                    (
                        RepoTabState::compute_refresh_snapshot(
                            repo.clone(),
                            perspective,
                            include_unchanged,
                            include_ignored,
                            include_assume,
                            include_skipped,
                            load_full_dir_tree,
                            diff_opts,
                            log_query,
                            log_page_offset,
                            first_parent,
                            journal_limit,
                            selected_file,
                            current_scope,
                            allow_fallback,
                        ),
                        worktrees,
                        summaries,
                        repo.inconsistent_submodules(),
                    )
                })
                .await;

            let _ = this.update(cx, |app, cx| {
                if my_gen == app.refresh_gen {
                    app.refresh_in_flight = false;
                    let current_log = log_generation == app.log_page_gen && perspective == app.perspective;
                    let had_diff_update = diff_generation == app.diff_gen && snap.diff_update.is_some();
                    if diff_generation != app.diff_gen {
                        snap.diff_update = None;
                    }
                    if !current_log {
                        snap.log_page = None;
                    }
                    let mut should_prefetch_wt = false;
                    if let Some(tab) = app.tabs.iter_mut().find(|tab| tab.session_id == session) {
                        tab.inconsistent_submodules = inconsistent;
                        tab.apply_refresh(snap);
                        if had_diff_update
                            && tab.previewing_stash.is_none()
                            && let Some(ref sel_path) = selected_file_cache
                            && tab.selected_files.first().map(String::as_str) == Some(sel_path.as_str())
                        {
                            let key = WorkingTreeDiffKey {
                                status_revision: tab.status_revision,
                                path: sel_path.clone(),
                                requested_scope: current_scope_cache.clone(),
                                allow_fallback,
                                options: diff_opts,
                            };
                            tab.diff_cache.insert_working_tree(
                                key,
                                tab.diff_scope.clone(),
                                tab.current_diffs.clone(),
                                tab.current_file_eol,
                                Instant::now(),
                            );
                            should_prefetch_wt = true;
                        }
                        if current_log && let Ok(trees) = worktrees {
                            tab.apply_worktree_list(trees);
                            if perspective == crate::foundation::Perspective::Agents {
                                tab.worktree_summaries = summaries;
                            }
                            if perspective == crate::foundation::Perspective::Agents
                                && tab
                                    .selected_commit_hash
                                    .as_ref()
                                    .is_some_and(|hash| !tab.log_commits.iter().any(|commit| commit.hash == *hash))
                            {
                                tab.clear_commit_selection();
                            }
                        }
                    }
                    if app.active_tab().is_some_and(|tab| tab.session_id == session)
                        && perspective == crate::foundation::Perspective::WorkingTree
                    {
                        app.reload_journal_comparison(cx);
                    }
                    if should_prefetch_wt && app.active_tab().is_some_and(|tab| tab.session_id == session) {
                        app.prefetch_working_tree_neighbors(cx);
                    }
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn load_workflow_reflog_async(&mut self, cx: &mut Context<Self>) {
        let Some(tab) = self.active_tab_mut() else {
            return;
        };
        let repo = tab.repo.clone();
        tab.reflog_request = tab.reflog_request.wrapping_add(1);
        let request = (tab.session_id, tab.reflog_request);
        let refresh = self.refresh_gen;
        self.begin_job(self.t("busy.loading_reflog").to_string(), cx);
        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let entries = cx.background_executor().spawn(async move { repo.reflog(60).unwrap_or_default() }).await;
            let _ = this.update(cx, |app, cx| {
                app.end_job(cx);
                if app.refresh_gen != refresh
                    || app.active_tab().is_none_or(|tab| (tab.session_id, tab.reflog_request) != request)
                {
                    return;
                }
                if let Some(tab) = app.active_tab_mut() {
                    tab.reflog_entries = Rc::new(entries);
                }
                cx.notify();
            });
        })
        .detach();
    }
}
