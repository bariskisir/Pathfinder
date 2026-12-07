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
        self.open_toolbar_dropdown = None;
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
                        let (default_master, default_remote) = app
                            .tabs
                            .iter()
                            .find(|t| t.repo.root() == canonical_root.as_path())
                            .map(|tab| {
                                let head = tab
                                    .status
                                    .branch
                                    .head_name
                                    .clone()
                                    .filter(|h| !h.is_empty())
                                    .unwrap_or_else(|| "master".to_string());
                                let rem = tab
                                    .remotes
                                    .iter()
                                    .find(|r| r.name == "origin")
                                    .or_else(|| tab.remotes.first())
                                    .map(|r| r.name.clone())
                                    .unwrap_or_else(|| "origin".to_string());
                                (head, rem)
                            })
                            .unwrap_or_else(|| ("master".to_string(), "origin".to_string()));
                        if let Some(tab) = app
                            .tabs
                            .iter_mut()
                            .find(|t| t.repo.root() == canonical_root.as_path())
                        {
                            tab.git_flow_cfg = cfg_opt.clone();
                        }
                        let (mode, master, develop, remote, feat, rel, hotfix, support, vtag) =
                            match cfg_opt {
                                Some(cfg) => (
                                    cfg.mode,
                                    cfg.master_branch,
                                    cfg.develop_branch,
                                    cfg.remote,
                                    cfg.feature_prefix,
                                    cfg.release_prefix,
                                    cfg.hotfix_prefix,
                                    cfg.support_prefix,
                                    cfg.version_tag_prefix,
                                ),
                                None => (
                                    pathfinder_git::GitFlowMode::Light,
                                    default_master,
                                    "develop".to_string(),
                                    default_remote,
                                    "feature/".to_string(),
                                    "release/".to_string(),
                                    "hotfix/".to_string(),
                                    "support/".to_string(),
                                    String::new(),
                                ),
                            };
                        app.gf_cfg_mode = mode;
                        app.gf_cfg_remote = remote;
                        app.gf_remote_picker_open = false;
                        app.gf_master_input
                            .update(cx, |s, cx| s.set_value(master, window, cx));
                        app.gf_develop_input
                            .update(cx, |s, cx| s.set_value(develop, window, cx));
                        app.gf_feature_input
                            .update(cx, |s, cx| s.set_value(feat, window, cx));
                        app.gf_release_input
                            .update(cx, |s, cx| s.set_value(rel, window, cx));
                        app.gf_hotfix_input
                            .update(cx, |s, cx| s.set_value(hotfix, window, cx));
                        app.gf_support_input
                            .update(cx, |s, cx| s.set_value(support, window, cx));
                        app.gf_version_tag_input
                            .update(cx, |s, cx| s.set_value(vtag, window, cx));
                        app.modal = ActiveModal::GitFlowConfig;
                        cx.notify();
                    });
                });
            },
        )
        .detach();
    }

    /// Opens a Git-Flow action modal (`StartFeature`, `IntegrateDevelop`, `FinishFeature`,
    /// `StartHotfix`, `FinishHotfix`, `StartRelease`, `FinishRelease`, `StartSupport`)
    /// pre-populated with the active branch/base defaults from the repository's Git-Flow config.
    pub fn open_git_flow_action_modal(
        &mut self,
        kind: crate::state::GitFlowActionKind,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use crate::state::GitFlowActionKind;
        self.open_menu = None;
        self.open_toolbar_dropdown = None;
        self.context_menu = None;
        self.gf_base_picker_open = false;

        let (cfg, head) = self
            .active_tab()
            .map(|t| {
                (
                    t.git_flow_cfg.clone().unwrap_or_default(),
                    t.status.branch.head_name.clone().unwrap_or_default(),
                )
            })
            .unwrap_or_default();

        let dev_base = if cfg.mode == pathfinder_git::GitFlowMode::Light {
            cfg.master_branch.clone()
        } else {
            cfg.develop_branch.clone()
        };
        let default_base = match kind {
            GitFlowActionKind::StartFeature
            | GitFlowActionKind::StartRelease
            | GitFlowActionKind::IntegrateDevelop => dev_base,
            GitFlowActionKind::StartHotfix | GitFlowActionKind::StartSupport => {
                cfg.master_branch.clone()
            }
            GitFlowActionKind::FinishFeature
            | GitFlowActionKind::FinishRelease
            | GitFlowActionKind::FinishHotfix => cfg.develop_branch.clone(),
        };
        self.gf_action_base = default_base;

        let default_name = match kind {
            GitFlowActionKind::StartFeature => String::new(),
            GitFlowActionKind::FinishFeature => head
                .strip_prefix(&cfg.feature_prefix)
                .unwrap_or("")
                .to_string(),
            GitFlowActionKind::StartRelease => String::new(),
            GitFlowActionKind::FinishRelease => head
                .strip_prefix(&cfg.release_prefix)
                .unwrap_or("")
                .to_string(),
            GitFlowActionKind::StartHotfix => String::new(),
            GitFlowActionKind::FinishHotfix => head
                .strip_prefix(&cfg.hotfix_prefix)
                .unwrap_or("")
                .to_string(),
            GitFlowActionKind::StartSupport => String::new(),
            GitFlowActionKind::IntegrateDevelop => head,
        };
        let ph1 = match kind {
            GitFlowActionKind::StartFeature | GitFlowActionKind::FinishFeature => "Feature-1",
            GitFlowActionKind::StartRelease | GitFlowActionKind::FinishRelease => "1.0.0",
            GitFlowActionKind::StartHotfix | GitFlowActionKind::FinishHotfix => "1.0.1",
            GitFlowActionKind::StartSupport => "1.x",
            GitFlowActionKind::IntegrateDevelop => "",
        };
        self.open_modal_with_defaults(
            ActiveModal::GitFlowAction(kind),
            (ph1, &default_name),
            ("Tag message (optional)", ""),
            ("", ""),
            window,
            cx,
        );
    }

    /// Resets the Configure Git-Flow draft fields back to clean defaults.
    pub fn reset_git_flow_config_defaults(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let default_remote = self
            .active_tab()
            .and_then(|t| {
                t.remotes
                    .iter()
                    .find(|r| r.name == "origin")
                    .or_else(|| t.remotes.first())
                    .map(|r| r.name.clone())
            })
            .unwrap_or_else(|| "origin".to_string());
        let default_master = self
            .active_tab()
            .and_then(|t| t.status.branch.head_name.clone())
            .filter(|h| !h.is_empty())
            .unwrap_or_else(|| "master".to_string());
        self.gf_cfg_remote = default_remote;
        self.gf_remote_picker_open = false;
        self.gf_master_input
            .update(cx, |s, cx| s.set_value(default_master, window, cx));
        self.gf_develop_input
            .update(cx, |s, cx| s.set_value("develop", window, cx));
        self.gf_feature_input
            .update(cx, |s, cx| s.set_value("feature/", window, cx));
        self.gf_release_input
            .update(cx, |s, cx| s.set_value("release/", window, cx));
        self.gf_hotfix_input
            .update(cx, |s, cx| s.set_value("hotfix/", window, cx));
        self.gf_support_input
            .update(cx, |s, cx| s.set_value("support/", window, cx));
        self.gf_version_tag_input
            .update(cx, |s, cx| s.set_value("", window, cx));
        cx.notify();
    }
}
