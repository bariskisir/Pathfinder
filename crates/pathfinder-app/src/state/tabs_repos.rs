use crate::state::{ContextMenuState, ContextMenuTarget, PathFinderApp};
use gpui_kit::{AsyncApp, Context, Pixels, Point, WeakEntity};
use pathfinder_core::Perspective;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

impl PathFinderApp {
    pub fn open_context_menu(
        &mut self,
        target: ContextMenuTarget,
        position: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        self.open_menu = None;
        self.menu_scroll_offset = 0;
        self.context_menu_scroll_offset = 0;
        self.context_menu_submenu = None;
        self.context_menu = Some(ContextMenuState { target, position });
        cx.notify();
    }

    pub fn close_context_menu(&mut self, cx: &mut Context<Self>) {
        if self.context_menu.is_some() {
            self.context_menu = None;
            self.context_menu_scroll_offset = 0;
            self.context_menu_submenu = None;
            cx.notify();
        }
    }

    pub fn toggle_output_pane(&mut self, cx: &mut Context<Self>) {
        self.settings.pane_visibility.output = !self.settings.pane_visibility.output;
        self.persist_settings();
        cx.notify();
    }

    pub fn select_repo_bookmark(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        self.selected_repo_path = Some(path);
        cx.notify();
    }

    /// Reads primary remote URLs from `.git/config` off-thread for bookmarked repositories that
    /// are not currently open so platform icons render immediately in the Repositories pane.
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
        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let resolved = cx
                    .background_executor()
                    .spawn(async move {
                        missing
                            .into_iter()
                            .map(|p| {
                                let url = pathfinder_git::read_primary_remote_url(&p);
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
            },
        )
        .detach();
    }

    pub fn toggle_active_repo_dirs(&mut self, cx: &mut Context<Self>) {
        self.active_repo_dirs_expanded = !self.active_repo_dirs_expanded;
        self.settings.active_repo_dirs_expanded = self.active_repo_dirs_expanded;
        self.persist_settings();
        if self.active_repo_dirs_expanded
            && self.active_tab().is_some_and(|t| !t.dir_tree_full_loaded)
        {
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
            let kept = self.tabs.remove(keep_idx);
            let root = kept.repo.root().to_path_buf();
            self.tabs = vec![kept];
            self.active_tab_idx = 0;
            self.selected_repo_path = Some(root.clone());
            self.settings.open_tabs = vec![root];
            self.persist_settings();
            cx.notify();
        }
    }

    pub fn close_tab(&mut self, idx: usize, cx: &mut Context<Self>) {
        if idx >= self.tabs.len() {
            return;
        }
        let closing_active = idx == self.active_tab_idx;
        if closing_active {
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
        if self.tabs.is_empty() {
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
            }
            self.active_tab_idx = idx;
            self.selected_repo_path = Some(self.tabs[idx].repo.root().to_path_buf());
            self.open_menu = None;
            self.menu_scroll_offset = 0;
            match self.perspective {
                Perspective::WorkingTree | Perspective::Review => {
                    self.reload_active_diff_async(cx);
                    self.refresh_active_repo_with_recount(false, cx);
                }
                Perspective::LogGraph => {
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

    /// Activates an already-open repository synchronously (returning `true`), or
    /// starts an asynchronous open if not yet loaded (returning `false`).
    pub fn switch_to_open_repo_or_open(&mut self, path: &Path, cx: &mut Context<Self>) -> bool {
        if let Some(idx) = self.tabs.iter().position(|t| t.repo.root() == path) {
            self.switch_tab(idx, cx);
            return true;
        }
        self.open_repo_bookmark(path, cx);
        false
    }

    /// Starts the owned background watcher loop; dropping `PathFinderApp` cancels the task cleanly.
    pub fn start_watcher_poll_loop(&mut self, cx: &mut Context<Self>) {
        self.watcher_task = Some(cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                loop {
                    cx.background_executor()
                        .timer(Duration::from_millis(1_500))
                        .await;
                    let alive = this.update(cx, super::PathFinderApp::poll_watchers).is_ok();
                    if !alive {
                        break;
                    }
                }
            },
        ));
    }

    pub fn poll_watchers(&mut self, cx: &mut Context<Self>) {
        if !self.settings.auto_refresh_enabled || self.refresh_in_flight || self.active_jobs > 0 {
            return;
        }
        if let Some(last) = self.last_watcher_refresh
            && last.elapsed() < Duration::from_millis(1_200)
        {
            return;
        }
        let changed = self
            .active_tab()
            .and_then(|t| t.watcher.as_ref())
            .is_some_and(pathfinder_git::RepoWatcher::drain_changed);
        if changed {
            self.last_watcher_refresh = Some(Instant::now());
            self.refresh_active_repo_with_recount(false, cx);
        }
    }

    /// Periodically fetches inactive open repositories off the UI thread when enabled in
    /// settings; dropping `PathFinderApp` cancels the owned task cleanly.
    pub fn start_inactive_auto_fetch_loop(&mut self, cx: &mut Context<Self>) {
        self.auto_fetch_task = Some(cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                loop {
                    cx.background_executor()
                        .timer(Duration::from_secs(120))
                        .await;
                    let batch = this.update(cx, |app, _| {
                        if !app.settings.auto_fetch_inactive_repositories || app.active_jobs > 0 {
                            return None;
                        }
                        let repos: Vec<_> = app
                            .tabs
                            .iter()
                            .enumerate()
                            .filter(|(idx, tab)| {
                                *idx != app.active_tab_idx && !tab.remotes.is_empty()
                            })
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
                                let opts = pathfinder_git::FetchOptions {
                                    all: true,
                                    prune,
                                    tags,
                                    remote: None,
                                };
                                for repo in repos {
                                    let _ = repo.fetch(&opts);
                                }
                            })
                            .await;
                    }
                }
            },
        ));
    }
}
