use crate::state::{ActiveModal, PathFinderApp, PrefsTab, ToastKind};
use gpui_kit::{AppContext, Context, WeakEntity, Window};
use pathfinder_git::SshLookupTarget;

impl PathFinderApp {
    pub fn open_preferences_modal(
        &mut self,
        tab: PrefsTab,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_menu = None;
        self.menu_scroll_offset = 0;
        self.context_menu = None;
        self.context_menu_scroll_offset = 0;

        let custom_git = self
            .settings
            .git_executable
            .as_ref()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default();
        self.pref_git_path_input
            .update(cx, |s, cx| s.set_value(custom_git, window, cx));
        self.prefs_search_input
            .update(cx, |s, cx| s.set_value("", window, cx));
        self.prefs_low_level_filter_input
            .update(cx, |s, cx| s.set_value("", window, cx));
        self.prefs_low_level_value_input
            .update(cx, |s, cx| s.set_value("", window, cx));
        self.prefs_low_level_selected_key = None;
        self.prefs_shortcuts_filter_input
            .update(cx, |s, cx| s.set_value("", window, cx));
        self.prefs_shortcuts_assign_input
            .update(cx, |s, cx| s.set_value("", window, cx));
        self.prefs_selected_shortcut_idx = None;
        self.modal_input_1
            .update(cx, |s, cx| s.set_value("", window, cx));
        self.modal_input_2
            .update(cx, |s, cx| s.set_value("", window, cx));
        self.modal_input_3
            .update(cx, |s, cx| s.set_value("", window, cx));
        self.prefs_scroll_handle
            .set_offset(gpui_kit::point(gpui_kit::px(0.0), gpui_kit::px(0.0)));
        self.prefs_tree_scroll_handle
            .set_offset(gpui_kit::point(gpui_kit::px(0.0), gpui_kit::px(0.0)));
        self.modal = ActiveModal::Preferences(tab);
        cx.notify();

        // Populate global git user.name & user.email asynchronously so Preferences never blocks UI.
        if self.git_installation.is_available() {
            let runner = self.runner.clone();
            let wh = window.window_handle();
            cx.spawn(
                async move |this: WeakEntity<PathFinderApp>, cx: &mut gpui_kit::AsyncApp| {
                    let (name, email) = cx
                        .background_executor()
                        .spawn(async move {
                            let n = runner
                                .global_config_get("user.name")
                                .ok()
                                .flatten()
                                .unwrap_or_default();
                            let e = runner
                                .global_config_get("user.email")
                                .ok()
                                .flatten()
                                .unwrap_or_default();
                            (n, e)
                        })
                        .await;
                    let _ = cx.update_window(wh, |_, window, cx| {
                        let _ = this.update(cx, |app, cx| {
                            app.pref_git_name_input
                                .update(cx, |s, cx| s.set_value(name, window, cx));
                            app.pref_git_email_input
                                .update(cx, |s, cx| s.set_value(email, window, cx));
                            cx.notify();
                        });
                    });
                },
            )
            .detach();
        }
    }

    pub fn save_global_git_identity(&mut self, cx: &mut Context<Self>) {
        let name = self.pref_git_name_input.read(cx).value().trim().to_string();
        let email = self
            .pref_git_email_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        let runner = self.runner.clone();
        self.begin_job(self.t("busy.saving_git_identity").to_string(), cx);

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut gpui_kit::AsyncApp| {
                let res = cx
                    .background_executor()
                    .spawn(async move {
                        runner.global_config_set("user.name", &name)?;
                        runner.global_config_set("user.email", &email)?;
                        Ok::<(), pathfinder_git::GitError>(())
                    })
                    .await;
                let _ = this.update(cx, |app, cx| {
                    app.end_job(cx);
                    match res {
                        Ok(()) => {
                            let msg = app.t("toast.git_identity_saved").to_string();
                            app.notify_toast(ToastKind::Success, msg, cx);
                        }
                        Err(e) => app.notify_toast(ToastKind::Error, e.to_string(), cx),
                    }
                });
            },
        )
        .detach();
    }

    pub fn open_manage_remotes_modal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let has_origin = self
            .active_tab()
            .is_some_and(|t| t.remotes.iter().any(|r| r.name == "origin"));
        let default_name = if has_origin { "upstream" } else { "origin" };
        self.open_modal_with_defaults(
            ActiveModal::ManageRemotes {
                editing_remote: None,
                fetch_after_add: true,
                test_status: None,
            },
            ("Remote Name", default_name),
            ("Fetch URL", ""),
            ("Push URL", ""),
            window,
            cx,
        );
    }

    pub fn test_remote_url_async(&mut self, url: String, cx: &mut Context<Self>) {
        let trimmed = url.trim().to_string();
        if trimmed.is_empty() {
            let msg = self.t("toast.enter_remote_url").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        }
        let Some(repo) = self.active_tab().map(|t| t.repo.clone()) else {
            return;
        };
        self.begin_job(self.t("busy.testing_remote").to_string(), cx);

        let url_for_bg = trimmed.clone();
        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut gpui_kit::AsyncApp| {
                let res = cx
                    .background_executor()
                    .spawn(async move { repo.test_remote_connection(&url_for_bg) })
                    .await;
                let _ = this.update(cx, |app, cx| {
                    app.end_job(cx);
                    match res {
                        Ok(heads) => {
                            let status = (
                                true,
                                app.tf("remotes.test_ok", &[("count", &heads.to_string())]),
                            );
                            if let ActiveModal::ManageRemotes { test_status, .. } = &mut app.modal {
                                *test_status = Some(status);
                            }
                        }
                        Err(e) => {
                            let return_modal =
                                matches!(app.modal, ActiveModal::ManageRemotes { .. })
                                    .then(|| app.modal.clone());
                            let retry_url = trimmed.clone();
                            let handled = app.try_handle_ssh_host_key_error(
                                &e,
                                SshLookupTarget::Url(trimmed),
                                return_modal,
                                Box::new(move |app, cx| app.test_remote_url_async(retry_url, cx)),
                                cx,
                            );
                            if !handled
                                && let ActiveModal::ManageRemotes { test_status, .. } =
                                    &mut app.modal
                            {
                                *test_status = Some((false, e.to_string()));
                            }
                        }
                    }
                    cx.notify();
                });
            },
        )
        .detach();
    }
}
