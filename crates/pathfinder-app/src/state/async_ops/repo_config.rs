use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use gpui_kit::{AppContext, AsyncApp, Context, WeakEntity, Window};

impl PathFinderApp {
    /// Opens the `.git/config` repository settings modal after loading config entries off-thread.
    pub fn open_repo_settings_modal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_menu = None;
        self.context_menu = None;
        let Some(repo) = self.active_tab().map(|t| t.repo.clone()) else {
            return;
        };
        let wh = window.window_handle();
        let busy = self.t("busy.loading_config").to_string();
        self.begin_job(busy, cx);

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let entries = cx
                    .background_executor()
                    .spawn(async move { repo.config_list_local().unwrap_or_default() })
                    .await;
                let _ = cx.update_window(wh, |_, window, cx| {
                    let _ = this.update(cx, |app, cx| {
                        app.end_job(cx);
                        app.open_modal_with_defaults(
                            ActiveModal::RepoSettings { entries },
                            ("Config key", "user.name"),
                            ("Value", ""),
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

    /// Saves a local `.git/config` entry asynchronously and updates the open settings modal.
    pub fn save_repo_config_async(&mut self, key: String, value: String, cx: &mut Context<Self>) {
        let trimmed_key = key.trim().to_string();
        if trimmed_key.is_empty() {
            let msg = self.t("toast.fill_required_fields").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        }
        let Some(repo) = self.active_tab().map(|t| t.repo.clone()) else {
            return;
        };
        let k_disp = trimmed_key.clone();
        let busy = self.tf("busy.updating_config", &[("key", &k_disp)]);
        self.begin_job(busy, cx);

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let (res, entries) = cx
                    .background_executor()
                    .spawn(async move {
                        let res = repo.config_set_local(&trimmed_key, &value);
                        let entries = repo.config_list_local().unwrap_or_default();
                        (res, entries)
                    })
                    .await;

                let _ = this.update(cx, |app, cx| {
                    app.end_job(cx);
                    app.modal = ActiveModal::RepoSettings { entries };
                    match res {
                        Ok(()) => {
                            app.refresh_active_repo_with_recount(false, cx);
                            let msg = app.tf("toast.updated_config", &[("key", &k_disp)]);
                            app.notify_toast(ToastKind::Success, msg, cx);
                        }
                        Err(e) => app.notify_toast(ToastKind::Error, e.to_string(), cx),
                    }
                });
            },
        )
        .detach();
    }
}
