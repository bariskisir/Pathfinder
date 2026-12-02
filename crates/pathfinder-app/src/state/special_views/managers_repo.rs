use crate::state::{ActiveModal, PathFinderApp};
use gpui_kit::{AppContext, AsyncApp, Context, WeakEntity, Window};

impl PathFinderApp {
    pub fn open_sparse_checkout_manager(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_menu = None;
        let repo_opt = self.active_tab().map(|t| t.repo.clone());
        let wh = window.window_handle();
        let busy = self.t("busy.inspecting_sparse").to_string();
        self.begin_job(busy, cx);

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let info = cx
                    .background_executor()
                    .spawn(async move {
                        repo_opt
                            .and_then(|repo| repo.sparse_checkout_status().ok())
                            .unwrap_or(pathfinder_git::SparseCheckoutInfo {
                                enabled: false,
                                cone_mode: true,
                                patterns: Vec::new(),
                            })
                    })
                    .await;

                let _ = cx.update_window(wh, |_, window, cx| {
                    let _ = this.update(cx, |app, cx| {
                        app.end_job(cx);
                        let joined = info.patterns.join(" ");
                        let cone = info.cone_mode;
                        app.open_modal_with_defaults(
                            ActiveModal::SparseCheckoutManager { info, cone },
                            ("Directory / pattern list (space-separated)", &joined),
                            ("", ""),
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

    pub fn open_rerere_manager(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_menu = None;
        let repo_opt = self.active_tab().map(|t| t.repo.clone());
        let wh = window.window_handle();
        let busy = self.t("busy.inspecting_rerere").to_string();
        self.begin_job(busy, cx);

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let (status, diff_preview) = cx
                    .background_executor()
                    .spawn(async move {
                        repo_opt
                            .map(|repo| {
                                let st =
                                    repo.rerere_status()
                                        .unwrap_or(pathfinder_git::RerereStatus {
                                            enabled: false,
                                            recorded_entries: 0,
                                            active_conflicts: Vec::new(),
                                        });
                                let diff = repo.rerere_diff().unwrap_or_default();
                                (st, diff)
                            })
                            .unwrap_or_else(|| {
                                (
                                    pathfinder_git::RerereStatus {
                                        enabled: false,
                                        recorded_entries: 0,
                                        active_conflicts: Vec::new(),
                                    },
                                    String::new(),
                                )
                            })
                    })
                    .await;

                let _ = cx.update_window(wh, |_, window, cx| {
                    let _ = this.update(cx, |app, cx| {
                        app.end_job(cx);
                        app.open_modal_with_defaults(
                            ActiveModal::RerereManager {
                                status,
                                diff_preview,
                            },
                            ("Forget resolution for file path", ""),
                            ("", ""),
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

    pub fn open_hooks_manager(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_menu = None;
        let repo_opt = self.active_tab().map(|t| t.repo.clone());
        let wh = window.window_handle();
        let busy = self.t("busy.loading_hooks").to_string();
        self.begin_job(busy, cx);

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let hooks = cx
                    .background_executor()
                    .spawn(async move {
                        repo_opt
                            .and_then(|repo| repo.list_hooks().ok())
                            .unwrap_or_default()
                    })
                    .await;

                let _ = cx.update_window(wh, |_, window, cx| {
                    let _ = this.update(cx, |app, cx| {
                        app.end_job(cx);
                        app.open_modal_with_defaults(
                            ActiveModal::HooksManager { hooks },
                            ("Hook name (e.g. pre-commit)", "pre-commit"),
                            ("Hook script", "#!/bin/sh\nexit 0\n"),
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
}
