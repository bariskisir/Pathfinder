use crate::review::{PullRequestState, ReviewClient, ReviewCredentialStore, ReviewTarget};
use crate::state::{ActiveSpecialView, PathFinderApp, ReviewDetailTab};
use gpui_kit::{AsyncApp, Context, WeakEntity, Window};

impl PathFinderApp {
    pub(crate) fn default_create_pr_branches(&self) -> (String, String) {
        let Some(tab) = self.active_tab() else {
            return (String::new(), "main".to_string());
        };
        let source = tab
            .status
            .branch
            .head_name
            .clone()
            .filter(|s| !s.is_empty())
            .or_else(|| tab.branches.iter().find(|b| !b.is_remote).map(|b| b.name.clone()))
            .unwrap_or_default();

        let mut target = self.default_pr_base_branch();
        if target == source {
            if let Some(alt) = ["main", "master", "develop"].into_iter().find(|name| {
                *name != source.as_str() && tab.branches.iter().any(|b| !b.is_remote && b.name == *name)
            }) {
                target = alt.to_string();
            } else if let Some(alt) = tab
                .branches
                .iter()
                .filter_map(|b| {
                    if b.is_remote {
                        b.name.split_once('/').map(|(_, n)| n).filter(|n| *n != "HEAD").map(str::to_string)
                    } else {
                        Some(b.name.clone())
                    }
                })
                .find(|name| name != &source)
            {
                target = alt;
            }
        }
        (source, target)
    }

    pub fn set_review_state_filter(&mut self, filter: PullRequestState, cx: &mut Context<Self>) {
        if let Some(tab) = self.active_tab_mut()
            && let ActiveSpecialView::ReviewBoard(state) = &mut tab.special_view
        {
            state.state_filter = filter;
            state.page = 1;
            state.pull_requests.clear();
            state.selected_number = None;
            state.detail = None;
            state.creating_pr = false;
            state.merge_panel_open = false;
            state.inline_draft = None;
        }
        self.sync_review_board(cx);
    }

    pub fn set_review_page(&mut self, page: u32, cx: &mut Context<Self>) {
        if let Some(tab) = self.active_tab_mut()
            && let ActiveSpecialView::ReviewBoard(state) = &mut tab.special_view
        {
            state.page = page.max(1);
            state.pull_requests.clear();
            state.selected_number = None;
            state.detail = None;
            state.merge_panel_open = false;
            state.inline_draft = None;
        }
        self.sync_review_board(cx);
    }

    pub fn submit_review_search(&mut self, cx: &mut Context<Self>) {
        let query = self.review_ui.search_input.read(cx).value().trim().to_string();
        if let Some(tab) = self.active_tab_mut()
            && let ActiveSpecialView::ReviewBoard(state) = &mut tab.special_view
        {
            state.applied_search = query;
            state.page = 1;
            state.pull_requests.clear();
            state.selected_number = None;
            state.detail = None;
            state.creating_pr = false;
            state.inline_draft = None;
        }
        self.sync_review_board(cx);
    }

    pub fn set_review_detail_tab(&mut self, tab_kind: ReviewDetailTab, cx: &mut Context<Self>) {
        if let Some(tab) = self.active_tab_mut()
            && let ActiveSpecialView::ReviewBoard(state) = &mut tab.special_view
        {
            state.detail_tab = tab_kind;
            state.inline_draft = None;
        }
        cx.notify();
    }

    pub fn toggle_review_create_mode(&mut self, creating: bool, window: &mut Window, cx: &mut Context<Self>) {
        let defaults = creating.then(|| self.default_create_pr_branches());
        if creating {
            self.seed_create_pr_inputs(window, cx);
        }
        let mut init_repos = None;
        if let Some((src, dst)) = &defaults
            && let Some(tab) = self.active_tab()
            && let ActiveSpecialView::ReviewBoard(state) = &tab.special_view
        {
            let _ = (src, dst);
            init_repos = Some(self.default_create_pr_repos(&state.available_targets, state.target.as_ref()));
        }
        if let Some(tab) = self.active_tab_mut()
            && let ActiveSpecialView::ReviewBoard(state) = &mut tab.special_view
        {
            state.creating_pr = creating;
            state.create_pr_draft = false;
            state.create_pr_picker = None;
            if let Some((src, dst)) = defaults {
                state.create_pr_source = src;
                state.create_pr_target = dst;
            }
            if let Some((repos, src_repo, dst_repo)) = init_repos {
                state.create_pr_repos = repos;
                if state.create_pr_source_repo.is_empty() {
                    state.create_pr_source_repo = src_repo;
                }
                if state.create_pr_target_repo.is_empty() {
                    state.create_pr_target_repo = dst_repo;
                }
            }
            state.merge_panel_open = false;
            state.inline_draft = None;
        }
        cx.notify();
        if creating {
            self.load_create_pr_metadata_async(cx);
        }
    }

    pub(crate) fn default_create_pr_repos(
        &self,
        available: &[ReviewTarget],
        current: Option<&ReviewTarget>,
    ) -> (Vec<ReviewTarget>, String, String) {
        let mut repos: Vec<ReviewTarget> = Vec::new();
        for item in available.iter().chain(current) {
            if !repos.iter().any(|r| r.project_path.eq_ignore_ascii_case(&item.project_path)) {
                repos.push(item.clone());
            }
        }
        let origin_path = repos
            .iter()
            .find(|r| r.remote_name.eq_ignore_ascii_case("origin"))
            .or(current)
            .or_else(|| repos.first())
            .map(|r| r.project_path.clone())
            .unwrap_or_default();
        let upstream_path = repos
            .iter()
            .find(|r| r.remote_name.eq_ignore_ascii_case("upstream"))
            .or(current)
            .or_else(|| repos.first())
            .map(|r| r.project_path.clone())
            .unwrap_or_else(|| origin_path.clone());
        (repos, origin_path, upstream_path)
    }

    pub fn select_create_pr_repo(&mut self, is_source: bool, project_path: String, cx: &mut Context<Self>) {
        let fetch_target = self.active_tab_mut().and_then(|tab| {
            let ActiveSpecialView::ReviewBoard(state) = &mut tab.special_view else {
                return None;
            };
            if is_source {
                state.create_pr_source_repo = project_path.clone();
            } else {
                state.create_pr_target_repo = project_path.clone();
            }
            state.create_pr_picker = None;
            let cached = state.create_pr_remote_branches.contains_key(&project_path);
            if cached || cfg!(any(test, feature = "test-support")) {
                return None;
            }
            state
                .create_pr_repos
                .iter()
                .find(|r| r.project_path.eq_ignore_ascii_case(&project_path))
                .cloned()
                .map(|t| (tab.repo.root().to_path_buf(), t))
        });
        cx.notify();

        let Some((root, target)) = fetch_target else {
            return;
        };
        let path_key = target.project_path.clone();
        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let branches = cx
                .background_executor()
                .spawn(async move {
                    let token = ReviewCredentialStore::load_token(target.provider, &target.host).ok()?;
                    let client = ReviewClient::new(target, token).ok()?;
                    client.list_repo_branches().ok()
                })
                .await;
            let _ = this.update(cx, |app, cx| {
                if let Some(brs) = branches
                    && let Some(tab) = app.tabs.iter_mut().find(|t| t.repo.root() == root)
                    && let ActiveSpecialView::ReviewBoard(state) = &mut tab.special_view
                {
                    state.create_pr_remote_branches.insert(path_key, brs);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn load_create_pr_metadata_async(&mut self, cx: &mut Context<Self>) {
        if cfg!(any(test, feature = "test-support")) {
            return;
        }
        let Some((root, src_target, dst_target)) = self.active_tab_mut().and_then(|tab| {
            let ActiveSpecialView::ReviewBoard(state) = &mut tab.special_view else {
                return None;
            };
            let src_t = state
                .create_pr_repos
                .iter()
                .find(|r| r.project_path.eq_ignore_ascii_case(&state.create_pr_source_repo))
                .or(state.target.as_ref())
                .cloned()?;
            let dst_t = state
                .create_pr_repos
                .iter()
                .find(|r| r.project_path.eq_ignore_ascii_case(&state.create_pr_target_repo))
                .cloned()
                .unwrap_or_else(|| src_t.clone());
            state.create_pr_branches_loading = true;
            Some((tab.repo.root().to_path_buf(), src_t, dst_t))
        }) else {
            return;
        };
        cx.notify();

        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let res = cx
                .background_executor()
                .spawn(async move {
                    let token = ReviewCredentialStore::load_token(src_target.provider, &src_target.host).ok()?;
                    let src_client = ReviewClient::new(src_target.clone(), token.clone()).ok()?;
                    let (_src_def, parent) =
                        src_client.get_repo_parent_and_default_branch().unwrap_or((None, None));
                    let mut branch_map = std::collections::HashMap::new();
                    if let Ok(brs) = src_client.list_repo_branches() {
                        branch_map.insert(src_target.project_path.clone(), brs);
                    }
                    if !dst_target.project_path.eq_ignore_ascii_case(&src_target.project_path)
                        && let Ok(dst_client) = ReviewClient::new(dst_target.clone(), token.clone())
                        && let Ok(brs) = dst_client.list_repo_branches()
                    {
                        branch_map.insert(dst_target.project_path.clone(), brs);
                    }
                    if let Some(ref par) = parent
                        && !branch_map.contains_key(&par.project_path)
                        && let Ok(par_client) = ReviewClient::new(par.clone(), token)
                        && let Ok(brs) = par_client.list_repo_branches()
                    {
                        branch_map.insert(par.project_path.clone(), brs);
                    }
                    Some((parent, branch_map))
                })
                .await;

            let _ = this.update(cx, |app, cx| {
                if let Some(tab) = app.tabs.iter_mut().find(|t| t.repo.root() == root)
                    && let ActiveSpecialView::ReviewBoard(state) = &mut tab.special_view
                {
                    state.create_pr_branches_loading = false;
                    if let Some((parent_opt, branch_map)) = res {
                        for (k, v) in branch_map {
                            state.create_pr_remote_branches.insert(k, v);
                        }
                        if let Some(par) = parent_opt
                            && !state
                                .create_pr_repos
                                .iter()
                                .any(|r| r.project_path.eq_ignore_ascii_case(&par.project_path))
                        {
                            state.create_pr_repos.push(par);
                        }
                    }
                    cx.notify();
                }
            });
        })
        .detach();
    }
}
