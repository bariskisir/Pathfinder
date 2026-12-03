use crate::state::PathFinderApp;
use crate::state::repo_tab::{LOG_PAGE_SIZE, load_commit_detail};
use gpui_kit::{AsyncApp, Context, ScrollStrategy, WeakEntity};
use pathfinder_core::Perspective;
use pathfinder_git::compute_commit_graph;

impl PathFinderApp {
    /// Dynamically loads a bounded 100-commit page at `offset` off the UI thread,
    /// replacing the previous page so memory and rendered rows stay strictly <= 100.
    pub fn load_log_page_async(&mut self, offset: usize, cx: &mut Context<Self>) {
        let mut log_query = self.current_log_query(cx);
        let diff_opts = self.diff_options();
        let perspective = self.perspective;
        let Some(tab) = self.active_tab_mut() else {
            return;
        };
        tab.log_loading_more = true;
        let repo = tab.repo.clone();
        let canonical_root = repo.root().to_path_buf();
        let show_wt = tab.workflow_show_working_tree;
        log_query.first_parent = tab.log_first_parent;
        log_query.skip = offset;

        self.log_page_gen = self.log_page_gen.wrapping_add(1);
        let my_gen = self.log_page_gen;
        let start_disp = (offset + 1).to_string();
        let end_disp = (offset + LOG_PAGE_SIZE).to_string();
        let busy = self.tf(
            "busy.loading_log_page",
            &[("start", &start_disp), ("end", &end_disp)],
        );
        self.begin_job(busy, cx);

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let result = cx
                    .background_executor()
                    .spawn(async move {
                        let (commits, has_more) = repo
                            .log_page(&log_query, LOG_PAGE_SIZE)
                            .unwrap_or_else(|_| (Vec::new(), false));
                        let graph = compute_commit_graph(commits.clone());
                        let first_detail = if perspective == Perspective::LogGraph
                            || (perspective == Perspective::Workflow && !show_wt)
                        {
                            graph
                                .first()
                                .map(|row| load_commit_detail(&repo, &row.commit.hash, &diff_opts))
                        } else {
                            None
                        };
                        (commits, graph, has_more, first_detail)
                    })
                    .await;

                let _ = this.update(cx, |app, cx| {
                    if let Some(tab) = app
                        .tabs
                        .iter_mut()
                        .find(|t| t.repo.root() == canonical_root.as_path())
                    {
                        if my_gen == app.log_page_gen {
                            let (commits, graph, has_more, first_detail) = result;
                            tab.set_log_page(offset, commits, graph, has_more);
                            tab.log_scroll_handle.scroll_to_item(0, ScrollStrategy::Top);
                            tab.workflow_graph_scroll_handle
                                .scroll_to_item(0, ScrollStrategy::Top);
                            if let Some(detail) = first_detail {
                                tab.apply_commit_detail(detail);
                            }
                        } else {
                            tab.log_loading_more = false;
                        }
                    }
                    app.end_job(cx);
                });
            },
        )
        .detach();
    }

    /// Advances dynamically to the next 100-commit page (replacing the current 100 rows).
    pub fn load_next_log_page(&mut self, cx: &mut Context<Self>) {
        let Some(next_offset) = self.active_tab().and_then(|t| {
            (t.log_has_more && !t.log_loading_more).then_some(t.log_page_offset + LOG_PAGE_SIZE)
        }) else {
            return;
        };
        self.load_log_page_async(next_offset, cx);
    }

    /// Rewinds dynamically to the previous 100-commit page.
    pub fn load_prev_log_page(&mut self, cx: &mut Context<Self>) {
        let Some(prev_offset) = self.active_tab().and_then(|t| {
            (t.log_page_offset > 0 && !t.log_loading_more)
                .then_some(t.log_page_offset.saturating_sub(LOG_PAGE_SIZE))
        }) else {
            return;
        };
        self.load_log_page_async(prev_offset, cx);
    }

    /// Resets back to the first page (`1–100`).
    pub fn load_first_log_page(&mut self, cx: &mut Context<Self>) {
        if self.active_tab().is_some_and(|t| !t.log_loading_more) {
            self.load_log_page_async(0, cx);
        }
    }

    /// Compatibility alias advancing to the next 100-commit page.
    pub fn load_more_log_commits(&mut self, cx: &mut Context<Self>) {
        self.load_next_log_page(cx);
    }
}
