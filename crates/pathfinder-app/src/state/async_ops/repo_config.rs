use crate::state::{ActiveModal, PathFinderApp, RepoSettingsDraft, RepoSettingsTab, ToastKind};
use gpui_kit::{AppContext, AsyncApp, Context, WeakEntity, Window};

impl PathFinderApp {
    /// Opens the tabbed Repository Settings modal after loading local + effective config off-thread.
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
                let (entries, eff_name, eff_email) = cx
                    .background_executor()
                    .spawn(async move {
                        let entries = repo.config_list_local().unwrap_or_default();
                        let name = repo.config_get("user.name").ok().flatten();
                        let email = repo.config_get("user.email").ok().flatten();
                        (entries, name, email)
                    })
                    .await;
                let _ = cx.update_window(wh, |_, window, cx| {
                    let _ = this.update(cx, |app, cx| {
                        app.end_job(cx);
                        let draft = RepoSettingsDraft::from_entries(&entries, eff_name, eff_email);
                        app.repo_settings_tab = RepoSettingsTab::User;
                        app.repo_settings_initial = draft.clone();
                        app.repo_settings_draft = draft;
                        app.modal = ActiveModal::RepoSettings { entries };
                        app.sync_repo_settings_inputs(window, cx);
                        cx.notify();
                    });
                });
            },
        )
        .detach();
    }

    pub fn flush_repo_settings_inputs(&mut self, cx: &Context<Self>) {
        let v1 = self.modal_input_1.read(cx).value().to_string();
        let v2 = self.modal_input_2.read(cx).value().to_string();
        let d = &mut self.repo_settings_draft;
        match self.repo_settings_tab {
            RepoSettingsTab::User => (d.user_name, d.user_email) = (v1, v2),
            RepoSettingsTab::Credentials => d.credential_helper = v1,
            RepoSettingsTab::Signing => (d.signing_key, d.gpg_program) = (v1, v2),
            RepoSettingsTab::Encoding => d.text_encoding = v1,
            RepoSettingsTab::TagGrouping => {
                (d.tag_group_patterns, d.tag_single_patterns) = (v1, v2)
            }
            RepoSettingsTab::FetchPull | RepoSettingsTab::Push | RepoSettingsTab::RawConfig => {}
        }
    }

    pub fn sync_repo_settings_inputs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let d = &self.repo_settings_draft;
        let (v1, v2) = match self.repo_settings_tab {
            RepoSettingsTab::User => (d.user_name.clone(), d.user_email.clone()),
            RepoSettingsTab::Credentials => (d.credential_helper.clone(), String::new()),
            RepoSettingsTab::Signing => (d.signing_key.clone(), d.gpg_program.clone()),
            RepoSettingsTab::Encoding => (d.text_encoding.clone(), String::new()),
            RepoSettingsTab::TagGrouping => {
                (d.tag_group_patterns.clone(), d.tag_single_patterns.clone())
            }
            RepoSettingsTab::FetchPull | RepoSettingsTab::Push => (String::new(), String::new()),
            RepoSettingsTab::RawConfig => ("user.name".to_string(), String::new()),
        };
        self.modal_input_1
            .update(cx, |s, cx| s.set_value(v1, window, cx));
        self.modal_input_2
            .update(cx, |s, cx| s.set_value(v2, window, cx));
    }

    pub fn switch_repo_settings_tab(
        &mut self,
        next: RepoSettingsTab,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.repo_settings_tab == next {
            return;
        }
        self.flush_repo_settings_inputs(cx);
        self.repo_settings_tab = next;
        self.sync_repo_settings_inputs(window, cx);
        cx.notify();
    }

    pub fn save_repo_settings_draft_async(&mut self, cx: &mut Context<Self>) {
        self.flush_repo_settings_inputs(cx);
        let updates = self
            .repo_settings_draft
            .diff_updates(&self.repo_settings_initial);
        if updates.is_empty() {
            self.modal = ActiveModal::None;
            cx.notify();
            return;
        }
        let Some(repo) = self.active_tab().map(|t| t.repo.clone()) else {
            return;
        };
        let busy = self.t("busy.loading_config").to_string();
        let ok_msg = self.t("repo_settings.saved_toast").to_string();
        self.begin_job(busy, cx);

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let res = cx
                    .background_executor()
                    .spawn(async move {
                        for (k, val_opt) in updates {
                            match val_opt {
                                Some(v) => repo.config_set_local(k, &v)?,
                                None => repo.config_unset_local(k)?,
                            }
                        }
                        Ok::<(), pathfinder_git::GitError>(())
                    })
                    .await;
                let _ = this.update(cx, |app, cx| {
                    app.end_job(cx);
                    match res {
                        Ok(()) => {
                            app.modal = ActiveModal::None;
                            app.refresh_active_repo_with_recount(false, cx);
                            app.notify_toast(ToastKind::Success, ok_msg, cx);
                        }
                        Err(e) => app.notify_toast(ToastKind::Error, e.to_string(), cx),
                    }
                });
            },
        )
        .detach();
    }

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
