use crate::foundation::Perspective;
use crate::state::PathFinderApp;
use gpui_kit::{AsyncApp, Context, WeakEntity};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

impl PathFinderApp {
    pub(crate) fn active_session(&self) -> Option<uuid::Uuid> {
        self.active_tab().map(|tab| tab.session_id)
    }
    pub(crate) fn finish_repo_job(&mut self, origin: Option<uuid::Uuid>, cx: &mut Context<Self>) -> bool {
        self.end_job(cx);
        if self.active_session() == origin {
            return true;
        }
        if let Some(tab) = self.tabs.iter_mut().find(|tab| Some(tab.session_id) == origin) {
            tab.needs_refresh = true;
        }
        false
    }

    pub fn open_repo_bookmark(&mut self, path: &Path, cx: &mut Context<Self>) {
        if let Err(e) = self.open_repository_path(path.to_path_buf(), cx) {
            self.notify_toast(crate::state::ToastKind::Error, e.to_string(), cx);
        }
    }

    pub fn toggle_output_pane(&mut self, cx: &mut Context<Self>) {
        self.settings.pane_visibility.output = !self.settings.pane_visibility.output;
        self.persist_settings();
        cx.notify();
    }

    pub fn select_repo_bookmark(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        if self.settings.reopen_last_repos
            && self.settings.open_tabs.last() != Some(&path)
            && self.settings.recent_repos.iter().any(|bookmark| bookmark.path == path)
        {
            self.settings.set_active_open_repo(path.clone());
            self.persist_settings();
        }
        self.selected_repo_path = Some(path);
        cx.notify();
    }

    pub fn refresh_closed_repo_remote_urls_async(&mut self, cx: &mut Context<Self>) {
        let missing: Vec<PathBuf> = self
            .settings
            .recent_repos
            .iter()
            .map(|r| r.path.clone())
            .filter(|p| !self.repo_remote_urls.contains_key(p))
            .collect();
        if missing.is_empty() {
            return;
        }
        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let resolved = cx
                .background_executor()
                .spawn(async move {
                    missing
                        .into_iter()
                        .map(|p| {
                            let url = crate::git::read_primary_remote_url(&p);
                            (p, url)
                        })
                        .collect::<Vec<_>>()
                })
                .await;
            let _ = this.update(cx, |app, cx| {
                for (path, url) in resolved {
                    app.repo_remote_urls.insert(path, url);
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn toggle_active_repo_dirs(&mut self, cx: &mut Context<Self>) {
        self.active_repo_dirs_expanded = !self.active_repo_dirs_expanded;
        self.settings.active_repo_dirs_expanded = self.active_repo_dirs_expanded;
        self.persist_settings();
        if self.active_repo_dirs_expanded && self.active_tab().is_some_and(|t| !t.dir_tree_full_loaded) {
            self.load_full_directory_tree_async(cx);
        }
        cx.notify();
    }

    pub fn close_repo_by_path(&mut self, path: &Path, cx: &mut Context<Self>) {
        if let Some(idx) = self.tabs.iter().position(|t| t.repo.root() == path) {
            self.close_tab(idx, cx);
        }
    }

    pub fn close_other_tabs(&mut self, keep_path: &Path, cx: &mut Context<Self>) {
        if let Some(keep_idx) = self.tabs.iter().position(|t| t.repo.root() == keep_path) {
            for idx in (0..self.tabs.len()).rev() {
                if idx != keep_idx {
                    self.close_tab(idx, cx);
                }
            }
            self.switch_tab(0, cx);
        }
    }

    pub fn close_tab(&mut self, idx: usize, cx: &mut Context<Self>) {
        if idx >= self.tabs.len() {
            return;
        }
        let closing_active = idx == self.active_tab_idx;
        if closing_active {
            self.dismiss_clean_dialog();
            if matches!(
                self.modal,
                crate::state::ActiveModal::CommitInspector { .. }
                    | crate::state::ActiveModal::StashInspector { .. }
            ) {
                self.return_commit_inspector = None;
                self.close_inspector_modal(cx);
            }
            self.close_all_detached_detail_windows(cx);
        }
        self.open_repo_gen = self.open_repo_gen.wrapping_add(1);
        self.refresh_gen = self.refresh_gen.wrapping_add(1);
        self.refresh_in_flight = false;
        let closed_root = self.tabs[idx].repo.root().to_path_buf();
        self.tabs.remove(idx);
        self.settings.open_tabs.retain(|p| p != &closed_root);
        if idx < self.active_tab_idx {
            self.active_tab_idx -= 1;
        } else if self.tabs.is_empty() {
            self.active_tab_idx = 0;
        } else if self.active_tab_idx >= self.tabs.len() {
            self.active_tab_idx = self.tabs.len() - 1;
        }
        self.selected_repo_path = self.active_tab().map(|t| t.repo.root().to_path_buf());
        self.persist_settings();
        cx.notify();
    }

    pub fn switch_tab(&mut self, idx: usize, cx: &mut Context<Self>) {
        if idx < self.tabs.len() {
            if idx != self.active_tab_idx
                && let Some(prev) = self.tabs.get_mut(self.active_tab_idx)
            {
                prev.release_background_tab_buffers();
                self.dismiss_clean_dialog();
            }
            self.active_tab_idx = idx;
            if std::mem::take(&mut self.tabs[idx].needs_refresh) {
                self.refresh_active_repo_with_recount(true, cx);
            }
            self.selected_repo_path = Some(self.tabs[idx].repo.root().to_path_buf());
            self.open_menu = None;
            self.menu_scroll_offset = 0;
            match self.perspective {
                Perspective::WorkingTree | Perspective::Review => {
                    self.reload_active_diff_async(cx);
                    self.refresh_active_repo_with_recount(false, cx);
                }
                Perspective::LogGraph | Perspective::Agents => {
                    self.load_log_page_async(0, cx);
                }
                Perspective::Workflow => {
                    self.reload_active_diff_async(cx);
                    self.load_log_page_async(0, cx);
                }
            }
            cx.notify();
        }
    }

    pub fn switch_to_open_repo_or_open(&mut self, path: &Path, cx: &mut Context<Self>) -> bool {
        if let Some(idx) = self.tabs.iter().position(|t| t.repo.root() == path) {
            self.switch_tab(idx, cx);
            return true;
        }
        self.open_repo_bookmark(path, cx);
        false
    }

    pub fn start_watcher_poll_loop(&mut self, cx: &mut Context<Self>) {
        self.watcher_task = Some(cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            loop {
                cx.background_executor().timer(Duration::from_millis(1_500)).await;
                let alive = this.update(cx, PathFinderApp::poll_watchers).is_ok();
                if !alive {
                    break;
                }
            }
        }));
    }

    pub fn start_diff_cache_cleanup_loop(&mut self, cx: &mut Context<Self>) {
        self.diff_cache_cleanup_task =
            Some(cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                loop {
                    cx.background_executor().timer(Duration::from_secs(15)).await;
                    let alive = this.update(cx, |app, _| app.prune_expired_diff_caches()).is_ok();
                    if !alive {
                        break;
                    }
                }
            }));
    }

    pub fn prune_expired_diff_caches(&mut self) {
        let now = Instant::now();
        for tab in &mut self.tabs {
            tab.diff_cache.prune_expired(now);
        }
    }

    pub fn poll_watchers(&mut self, cx: &mut Context<Self>) {
        self.prune_expired_diff_caches();
        if !self.settings.auto_refresh_enabled || self.refresh_in_flight || self.active_jobs > 0 {
            return;
        }
        if let Some(last) = self.last_watcher_refresh
            && last.elapsed() < Duration::from_millis(1_200)
        {
            return;
        }
        let changed =
            self.active_tab().and_then(|t| t.watcher.as_ref()).is_some_and(crate::git::RepoWatcher::drain_changed);
        if changed {
            self.last_watcher_refresh = Some(Instant::now());
            self.refresh_active_repo_with_recount(false, cx);
        }
    }

    pub fn start_inactive_auto_fetch_loop(&mut self, cx: &mut Context<Self>) {
        self.auto_fetch_task = Some(cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            loop {
                cx.background_executor().timer(Duration::from_secs(120)).await;
                let batch = this.update(cx, |app, _| {
                    if !app.settings.auto_fetch_inactive_repositories || app.active_jobs > 0 {
                        return None;
                    }
                    let repos: Vec<_> = app
                        .tabs
                        .iter()
                        .enumerate()
                        .filter(|(idx, tab)| *idx != app.active_tab_idx && !tab.remotes.is_empty())
                        .map(|(_, tab)| tab.repo.clone())
                        .collect();
                    if repos.is_empty() {
                        None
                    } else {
                        Some((repos, app.settings.fetch_prune, app.settings.fetch_tags))
                    }
                });
                let Ok(maybe_work) = batch else {
                    break;
                };
                if let Some((repos, prune, tags)) = maybe_work {
                    cx.background_executor()
                        .spawn(async move {
                            let opts = crate::git::FetchOptions { all: true, prune, tags, remote: None };
                            for repo in repos {
                                let _ = repo.fetch(&opts);
                            }
                        })
                        .await;
                }
            }
        }));
    }
}
