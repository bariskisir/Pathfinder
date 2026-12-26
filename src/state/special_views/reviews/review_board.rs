use crate::git::parse_remote_url;
use crate::review::{
    PR_PAGE_SIZE, ReviewClient, ReviewCredentialStore, ReviewError, ReviewTarget, detect_github_targets,
    detect_review_target,
};
use crate::state::{ActiveSpecialView, PathFinderApp, ReviewBoardState, SplitFocusArea};
use gpui_kit::{AsyncApp, Context, WeakEntity, Window};

impl PathFinderApp {
    pub(crate) fn resolve_active_github_target(
        &self,
        preferred_remote: Option<&str>,
    ) -> Result<(ReviewTarget, Vec<ReviewTarget>), String> {
        let Some(tab) = self.active_tab() else {
            return Err(self.t("review.no_repo").to_string());
        };
        if tab.remotes.is_empty() {
            return Err(self.t("review.no_remote").to_string());
        }
        let targets = detect_github_targets(&tab.remotes, &self.settings.review_configs);
        if let Some(pref) = preferred_remote
            && let Some(found) = targets.iter().find(|t| t.remote_name == pref)
        {
            return Ok((found.clone(), targets));
        }
        if let Some(first) = targets.first() {
            return Ok((first.clone(), targets));
        }
        let remote = tab.remotes.iter().find(|r| r.name == "origin").or_else(|| tab.remotes.first());
        let Some(r) = remote else {
            return Err(self.t("review.no_remote").to_string());
        };
        let host = parse_remote_url(&r.fetch_url).map(|p| p.host);
        let cfg = host
            .as_deref()
            .and_then(|h| self.settings.review_configs.iter().find(|c| c.host.eq_ignore_ascii_case(h)));
        let custom_api = cfg.and_then(|c| c.api_base_url.as_deref());
        match detect_review_target(&r.name, &r.fetch_url, None, custom_api) {
            Ok(t) => Ok((t, targets)),
            Err(e) => Err(e.to_string()),
        }
    }

    pub(super) fn default_pr_base_branch(&self) -> String {
        let Some(tab) = self.active_tab() else {
            return "main".to_string();
        };
        for name in ["main", "master", "develop"] {
            if tab.branches.iter().any(|b| !b.is_remote && b.name == name) {
                return name.to_string();
            }
        }
        "main".to_string()
    }

    pub(crate) fn seed_create_pr_inputs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.modal_input_1.update(cx, |s, cx| s.set_value(String::new(), window, cx));
        self.review_ui.pr_body_input.update(cx, |s, cx| s.set_value(String::new(), window, cx));
    }

    pub fn open_review_board(&mut self, creating_pr: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.open_menu = None;
        self.context_menu = None;
        self.detail_windows.focus_special_view = true;
        self.special_view_focus = SplitFocusArea::List;

        let (target, available_targets, error) = match self.resolve_active_github_target(None) {
            Ok((t, list)) => (Some(t), list, None),
            Err(e) => (None, Vec::new(), Some(e)),
        };

        let (create_pr_source, create_pr_target) = self.default_create_pr_branches();
        let (create_pr_repos, create_pr_source_repo, create_pr_target_repo) =
            self.default_create_pr_repos(&available_targets, target.as_ref());
        if creating_pr {
            self.seed_create_pr_inputs(window, cx);
        }
        self.review_ui.search_input.update(cx, |s, cx| s.set_value(String::new(), window, cx));

        let should_sync = target.is_some() && !creating_pr;
        if let Some(tab) = self.active_tab_mut() {
            tab.special_view = ActiveSpecialView::ReviewBoard(Box::new(ReviewBoardState {
                target,
                available_targets,
                loading: should_sync,
                error,
                creating_pr,
                create_pr_repos,
                create_pr_source_repo,
                create_pr_target_repo,
                create_pr_source,
                create_pr_target,
                ..ReviewBoardState::default()
            }));
        }
        cx.notify();

        if creating_pr {
            self.load_create_pr_metadata_async(cx);
        } else if should_sync {
            self.sync_review_board(cx);
        }
    }

    pub fn switch_review_remote(&mut self, remote_name: &str, cx: &mut Context<Self>) {
        let Ok((target, available_targets)) = self.resolve_active_github_target(Some(remote_name)) else {
            return;
        };
        if let Some(tab) = self.active_tab_mut()
            && let ActiveSpecialView::ReviewBoard(state) = &mut tab.special_view
        {
            state.target = Some(target);
            state.available_targets = available_targets;
            state.page = 1;
            state.pull_requests.clear();
            state.selected_number = None;
            state.detail = None;
            state.inline_draft = None;
        }
        self.sync_review_board(cx);
    }

    pub fn sync_review_board(&mut self, cx: &mut Context<Self>) {
        let Some((root, target, state_filter, page, applied_search, wanted_number)) =
            self.active_tab_mut().and_then(|tab| {
                let ActiveSpecialView::ReviewBoard(state) = &mut tab.special_view else {
                    return None;
                };
                let t = state.target.clone()?;
                state.loading = true;
                state.detail_loading = false;
                state.error = None;
                state.needs_token = false;
                Some((
                    tab.repo.root().to_path_buf(),
                    t,
                    state.state_filter,
                    state.page.max(1),
                    state.applied_search.clone(),
                    state.selected_number,
                ))
            })
        else {
            return;
        };

        self.review_ui.review_gen = self.review_ui.review_gen.wrapping_add(1);
        let req_gen = self.review_ui.review_gen;
        let busy = self.t("busy.review_sync").to_string();
        self.begin_job(busy, cx);

        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let res = cx
                .background_executor()
                .spawn(async move {
                    let token = ReviewCredentialStore::load_token(target.provider, &target.host)?;
                    let client = ReviewClient::new(target, token)?;
                    let page_res = client.list_pull_requests(
                        state_filter,
                        page,
                        PR_PAGE_SIZE,
                        (!applied_search.is_empty()).then_some(applied_search.as_str()),
                    )?;
                    let target_num = wanted_number
                        .filter(|n| page_res.items.iter().any(|p| p.number == *n))
                        .or_else(|| page_res.items.first().map(|p| p.number));
                    let detail = target_num.and_then(|num| client.get_pull_request_detail(num).ok());
                    Ok::<_, ReviewError>((page_res, target_num, detail))
                })
                .await;

            let _ = this.update(cx, |app, cx| {
                app.end_job(cx);
                if app.review_ui.review_gen != req_gen {
                    return;
                }
                if let Some(tab) = app.tabs.iter_mut().find(|t| t.repo.root() == root)
                    && let ActiveSpecialView::ReviewBoard(state) = &mut tab.special_view
                {
                    state.loading = false;
                    state.detail_loading = false;
                    match res {
                        Ok((page_res, sel_num, det)) => {
                            state.page = page_res.page;
                            state.has_next_page = page_res.has_next;
                            state.total_pages = page_res.total_pages;
                            state.total_count = page_res.total_count;
                            state.pull_requests = page_res.items;
                            state.selected_number = sel_num;
                            state.detail = det;
                            state.error = None;
                            state.needs_token = false;
                            state.selected_file_idx = 0;
                            state.inline_draft = None;
                        }
                        Err(ReviewError::MissingToken { .. }) => {
                            state.pull_requests.clear();
                            state.selected_number = None;
                            state.detail = None;
                            state.needs_token = true;
                            state.error = None;
                        }
                        Err(e) => {
                            state.error = Some(e.to_string());
                        }
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn select_review_pull_request(&mut self, number: u64, cx: &mut Context<Self>) {
        let Some((root, target)) = self.active_tab_mut().and_then(|tab| {
            let ActiveSpecialView::ReviewBoard(state) = &mut tab.special_view else {
                return None;
            };
            let t = state.target.clone()?;
            state.selected_number = Some(number);
            state.detail = None;
            state.detail_loading = true;
            state.error = None;
            state.creating_pr = false;
            state.merge_panel_open = false;
            state.selected_file_idx = 0;
            state.inline_draft = None;
            Some((tab.repo.root().to_path_buf(), t))
        }) else {
            return;
        };
        self.review_ui.files_scroll.scroll_to_item(0, gpui_kit::ScrollStrategy::Top);
        self.review_ui
            .files_scroll
            .base_handle()
            .set_offset(gpui_kit::point(gpui_kit::px(0.0), gpui_kit::px(0.0)));

        self.review_ui.review_gen = self.review_ui.review_gen.wrapping_add(1);
        let req_gen = self.review_ui.review_gen;
        let busy = self.t("review.loading_pr_detail").to_string();
        self.begin_job(busy, cx);
        cx.notify();

        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let res = cx
                .background_executor()
                .spawn(async move {
                    let token = ReviewCredentialStore::load_token(target.provider, &target.host)?;
                    let client = ReviewClient::new(target, token)?;
                    client.get_pull_request_detail(number)
                })
                .await;
            let _ = this.update(cx, |app, cx| {
                app.end_job(cx);
                if app.review_ui.review_gen != req_gen {
                    return;
                }
                if let Some(tab) = app.tabs.iter_mut().find(|t| t.repo.root() == root)
                    && let ActiveSpecialView::ReviewBoard(state) = &mut tab.special_view
                {
                    state.detail_loading = false;
                    if state.selected_number == Some(number) {
                        match res {
                            Ok(det) => {
                                state.detail = Some(det);
                                state.error = None;
                            }
                            Err(e) => {
                                state.error = Some(e.to_string());
                            }
                        }
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }
}
