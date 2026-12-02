use crate::state::{ActiveModal, PathFinderApp};
use gpui_kit::{AppContext, AsyncApp, Context, WeakEntity, Window};

impl PathFinderApp {
    /// Lazily loads submodules off the UI thread and opens the Submodules Manager modal.
    pub fn open_submodules_modal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_menu = None;
        self.context_menu = None;
        let Some(repo) = self.active_tab().map(|t| t.repo.clone()) else {
            return;
        };
        let canonical_root = repo.root().to_path_buf();
        let wh = window.window_handle();
        self.begin_job(self.t("busy.loading_submodules").to_string(), cx);
        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let subs = cx
                    .background_executor()
                    .spawn(async move { repo.list_submodules().unwrap_or_default() })
                    .await;
                let _ = cx.update_window(wh, |_, window, cx| {
                    let _ = this.update(cx, |app, cx| {
                        app.end_job(cx);
                        if let Some(tab) = app
                            .tabs
                            .iter_mut()
                            .find(|t| t.repo.root() == canonical_root.as_path())
                        {
                            tab.submodules = subs;
                        }
                        app.open_modal_with_defaults(
                            ActiveModal::SubmodulesManager,
                            ("URL", ""),
                            ("Path", ""),
                            ("", ""),
                            window,
                            cx,
                        );
                    });
                });
            },
        )
        .detach();
    }

    /// Lazily loads worktrees off the UI thread and opens the Worktrees Manager modal.
    pub fn open_worktrees_modal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_menu = None;
        self.context_menu = None;
        let Some(repo) = self.active_tab().map(|t| t.repo.clone()) else {
            return;
        };
        let canonical_root = repo.root().to_path_buf();
        let wh = window.window_handle();
        self.begin_job(self.t("busy.loading_worktrees").to_string(), cx);
        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let wts = cx
                    .background_executor()
                    .spawn(async move { repo.list_worktrees().unwrap_or_default() })
                    .await;
                let _ = cx.update_window(wh, |_, window, cx| {
                    let _ = this.update(cx, |app, cx| {
                        app.end_job(cx);
                        if let Some(tab) = app
                            .tabs
                            .iter_mut()
                            .find(|t| t.repo.root() == canonical_root.as_path())
                        {
                            tab.worktrees = wts;
                        }
                        app.open_modal_with_defaults(
                            ActiveModal::WorktreesManager,
                            ("Directory", ""),
                            ("Branch", ""),
                            ("Base", "HEAD"),
                            window,
                            cx,
                        );
                    });
                });
            },
        )
        .detach();
    }

    /// Lazily loads Git-Flow config off the UI thread and opens the Git-Flow Configuration modal.
    pub fn open_git_flow_config_modal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_menu = None;
        self.context_menu = None;
        let Some(repo) = self.active_tab().map(|t| t.repo.clone()) else {
            return;
        };
        let canonical_root = repo.root().to_path_buf();
        let wh = window.window_handle();
        self.begin_job(self.t("busy.loading_config").to_string(), cx);
        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let cfg_opt = cx
                    .background_executor()
                    .spawn(async move { repo.git_flow_config().ok().flatten() })
                    .await;
                let _ = cx.update_window(wh, |_, window, cx| {
                    let _ = this.update(cx, |app, cx| {
                        app.end_job(cx);
                        let cfg = cfg_opt.clone().unwrap_or_default();
                        if let Some(tab) = app
                            .tabs
                            .iter_mut()
                            .find(|t| t.repo.root() == canonical_root.as_path())
                        {
                            tab.git_flow_cfg = cfg_opt;
                        }
                        app.open_modal_with_defaults(
                            ActiveModal::GitFlowConfig,
                            ("Master", &cfg.master_branch),
                            ("Develop", &cfg.develop_branch),
                            ("Feature", &cfg.feature_prefix),
                            window,
                            cx,
                        );
                    });
                });
            },
        )
        .detach();
    }
}
