use crate::foundation::Perspective;
use crate::git::compute_commit_graph;
use crate::state::PathFinderApp;
use crate::state::repo_tab::{LOG_PAGE_SIZE, load_commit_detail};
use gpui_kit::{AsyncApp, Context, ScrollStrategy, WeakEntity};

impl PathFinderApp {
    pub fn load_log_page_async(&mut self, offset: usize, cx: &mut Context<Self>) {
        let mut log_query = self.current_log_query(cx);
        let diff_opts = self.diff_options();
        let perspective = self.perspective;
        let agents = perspective == Perspective::Agents;
        if agents {
            self.commit_gen = self.commit_gen.wrapping_add(1);
            self.commit_file_gen = self.commit_file_gen.wrapping_add(1);
        }
        let Some(tab) = self.active_tab_mut() else {
            return;
        };
        let checked = tab.checked_worktrees.clone();
        if agents {
            tab.clear_commit_selection();
            tab.set_log_page(offset, Vec::new(), Vec::new(), false);
        }
        tab.log_loading_more = true;
        let repo = tab.repo.clone();
        let session = tab.session_id;
        let show_wt = tab.workflow_show_working_tree;
        log_query.first_parent = tab.log_first_parent;
        log_query.skip = offset;

        self.log_page_gen = self.log_page_gen.wrapping_add(1);
        let my_gen = self.log_page_gen;
        let start_disp = (offset + 1).to_string();
        let end_disp = (offset + LOG_PAGE_SIZE).to_string();
        let busy = self.tf("busy.loading_log_page", &[("start", &start_disp), ("end", &end_disp)]);
        self.begin_job(busy, cx);

        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    let worktrees = agents.then(|| {
                        crate::state::repo_tab::agents::load_worktree_filter(
                            &repo,
                            checked.as_ref(),
                            &mut log_query,
                        )
                    });
                    let summaries = match &worktrees {
                        Some(Ok(trees)) => crate::state::repo_tab::agents::load_worktree_summaries(&repo, trees),
                        _ => Default::default(),
                    };
                    let (commits, has_more) = if agents && log_query.extra_refs.is_empty() {
                        (Vec::new(), false)
                    } else {
                        repo.log_page(&log_query, LOG_PAGE_SIZE).unwrap_or_default()
                    };
                    let graph = compute_commit_graph(commits.clone());
                    let first_detail = if matches!(perspective, Perspective::LogGraph | Perspective::Agents)
                        || (perspective == Perspective::Workflow && !show_wt)
                    {
                        graph.first().map(|row| load_commit_detail(&repo, &row.commit.hash, &diff_opts))
                    } else {
                        None
                    };
                    (commits, graph, has_more, first_detail, worktrees, summaries)
                })
                .await;

            let _ = this.update(cx, |app, cx| {
                if let Some(tab) = app.tabs.iter_mut().find(|t| t.session_id == session)
                    && my_gen == app.log_page_gen
                    && perspective == app.perspective
                {
                    let (commits, graph, has_more, first_detail, worktrees, summaries) = result;
                    tab.set_log_page(offset, commits, graph, has_more);
                    tab.log_scroll_handle.scroll_to_item(0, ScrollStrategy::Top);
                    tab.workflow_graph_scroll_handle.scroll_to_item(0, ScrollStrategy::Top);
                    if let Some(detail) = first_detail
                        && tab.selected_commit_hash.is_none()
                    {
                        tab.apply_commit_detail(detail);
                    }
                    match worktrees {
                        Some(Ok(trees)) => {
                            tab.apply_worktree_list(trees);
                            tab.worktree_summaries = summaries;
                        }
                        Some(Err(err)) => app.notify_toast(crate::state::ToastKind::Error, err.to_string(), cx),
                        None => {}
                    }
                }
                app.end_job(cx);
            });
        })
        .detach();
    }

    pub fn load_next_log_page(&mut self, cx: &mut Context<Self>) {
        let Some(next_offset) = self
            .active_tab()
            .and_then(|t| (t.log_has_more && !t.log_loading_more).then_some(t.log_page_offset + LOG_PAGE_SIZE))
        else {
            return;
        };
        self.load_log_page_async(next_offset, cx);
    }

    pub fn load_prev_log_page(&mut self, cx: &mut Context<Self>) {
        let Some(prev_offset) = self.active_tab().and_then(|t| {
            (t.log_page_offset > 0 && !t.log_loading_more)
                .then_some(t.log_page_offset.saturating_sub(LOG_PAGE_SIZE))
        }) else {
            return;
        };
        self.load_log_page_async(prev_offset, cx);
    }

    pub fn load_first_log_page(&mut self, cx: &mut Context<Self>) {
        if self.active_tab().is_some_and(|t| !t.log_loading_more) {
            self.load_log_page_async(0, cx);
        }
    }
}
