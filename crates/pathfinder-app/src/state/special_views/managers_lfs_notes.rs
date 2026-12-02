use crate::state::{ActiveModal, PathFinderApp};
use gpui_kit::{AppContext, AsyncApp, Context, WeakEntity, Window};

impl PathFinderApp {
    pub fn open_lfs_manager(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_menu = None;
        let repo_opt = self.active_tab().map(|t| t.repo.clone());
        let wh = window.window_handle();
        let busy = self.t("busy.inspecting_lfs").to_string();
        self.begin_job(busy, cx);

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let (status, locks) = cx
                    .background_executor()
                    .spawn(async move {
                        repo_opt
                            .map(|repo| {
                                let st =
                                    repo.lfs_status().unwrap_or(pathfinder_git::LfsStatusInfo {
                                        installed: false,
                                        version: None,
                                        tracked_patterns: Vec::new(),
                                        tracked_files: Vec::new(),
                                    });
                                let lk = repo.lfs_locks().unwrap_or_default();
                                (st, lk)
                            })
                            .unwrap_or_else(|| {
                                (
                                    pathfinder_git::LfsStatusInfo {
                                        installed: false,
                                        version: None,
                                        tracked_patterns: Vec::new(),
                                        tracked_files: Vec::new(),
                                    },
                                    Vec::new(),
                                )
                            })
                    })
                    .await;

                let _ = cx.update_window(wh, |_, window, cx| {
                    let _ = this.update(cx, |app, cx| {
                        app.end_job(cx);
                        app.open_modal_with_defaults(
                            ActiveModal::LfsManager { status, locks },
                            ("Track pattern (e.g. *.psd)", "*.psd"),
                            ("Lock / Unlock file path", ""),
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

    pub fn open_notes_manager(
        &mut self,
        commit_default: Option<String>,
        namespace: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_menu = None;
        let repo_opt = self.active_tab().map(|t| t.repo.clone());
        let target = commit_default.unwrap_or_else(|| {
            self.active_tab()
                .and_then(|t| t.selected_commit_hash.clone())
                .unwrap_or_else(|| "HEAD".to_string())
        });
        let ns_bg = namespace.clone();
        let wh = window.window_handle();
        let busy = self.t("busy.loading_notes").to_string();
        self.begin_job(busy, cx);

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let notes = cx
                    .background_executor()
                    .spawn(async move {
                        let ns_opt = (!ns_bg.trim().is_empty()).then_some(ns_bg.as_str());
                        repo_opt
                            .and_then(|repo| repo.list_notes(ns_opt).ok())
                            .unwrap_or_default()
                    })
                    .await;

                let _ = cx.update_window(wh, |_, window, cx| {
                    let _ = this.update(cx, |app, cx| {
                        app.end_job(cx);
                        app.open_modal_with_defaults(
                            ActiveModal::NotesManager {
                                namespace: namespace.clone(),
                                notes,
                            },
                            ("Commit / Ref", &target),
                            ("Note text", ""),
                            ("Namespace (optional)", &namespace),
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
