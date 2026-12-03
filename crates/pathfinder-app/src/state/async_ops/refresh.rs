use crate::state::PathFinderApp;
use crate::state::repo_tab::RepoTabState;
use gpui_kit::{AsyncApp, Context, WeakEntity};
use std::rc::Rc;

impl PathFinderApp {
    /// Refreshes the active repository asynchronously (recounts full commit history).
    pub fn refresh_active_repo(&mut self, cx: &mut Context<Self>) {
        self.refresh_active_repo_with_recount(true, cx);
    }

    /// Refreshes the active repository asynchronously with perspective awareness
    /// and generation-counter coalescing (never runs expensive inactive-view queries).
    pub fn refresh_active_repo_with_recount(&mut self, _recount_log: bool, cx: &mut Context<Self>) {
        let Some(tab) = self.active_tab() else {
            return;
        };
        let repo = tab.repo.clone();
        let canonical_root = repo.root().to_path_buf();
        let perspective = self.perspective;
        let include_unchanged = self.settings.file_filters.show_unchanged;
        let include_ignored = self.settings.file_filters.show_ignored;
        let include_assume = self.settings.file_filters.show_assume_unchanged;
        let include_skipped = self.settings.file_filters.show_skipped;
        let load_full_dir_tree = self.active_repo_dirs_expanded || tab.dir_tree_full_loaded;
        let diff_opts = self.diff_options();
        let log_query = self.current_log_query(cx);
        let log_page_offset = tab.log_page_offset;
        let first_parent = tab.log_first_parent;
        let journal_limit = tab.journal.len().min(300);
        let selected_file = tab.selected_files.first().cloned();
        let current_scope = tab.diff_scope.clone();

        self.refresh_gen = self.refresh_gen.wrapping_add(1);
        self.journal_load_gen = self.journal_load_gen.wrapping_add(1);
        let my_gen = self.refresh_gen;
        self.refresh_in_flight = true;
        let busy = self.t("busy.refreshing_repo").to_string();
        self.begin_job(busy, cx);

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let snap = cx
                    .background_executor()
                    .spawn(async move {
                        RepoTabState::compute_refresh_snapshot(
                            repo,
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
                        )
                    })
                    .await;

                let _ = this.update(cx, |app, cx| {
                    if my_gen == app.refresh_gen {
                        app.refresh_in_flight = false;
                        if let Some(tab) = app
                            .tabs
                            .iter_mut()
                            .find(|t| t.repo.root() == canonical_root.as_path())
                        {
                            tab.apply_refresh(snap);
                        }
                    }
                    app.end_job(cx);
                });
            },
        )
        .detach();
    }

    /// Lazily loads Workflow sidebar Reflog entries only when the user opens the Reflog tab.
    pub fn load_workflow_reflog_async(&mut self, cx: &mut Context<Self>) {
        let Some(repo) = self.active_tab().map(|t| t.repo.clone()) else {
            return;
        };
        let canonical_root = repo.root().to_path_buf();
        self.begin_job(self.t("busy.loading_reflog").to_string(), cx);
        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let entries = cx
                    .background_executor()
                    .spawn(async move { repo.reflog(60).unwrap_or_default() })
                    .await;
                let _ = this.update(cx, |app, cx| {
                    app.end_job(cx);
                    if let Some(tab) = app
                        .tabs
                        .iter_mut()
                        .find(|t| t.repo.root() == canonical_root.as_path())
                    {
                        tab.reflog_entries = Rc::new(entries);
                    }
                    cx.notify();
                });
            },
        )
        .detach();
    }
}
