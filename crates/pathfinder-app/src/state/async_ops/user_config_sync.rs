use crate::state::{ActiveModal, PathFinderApp, RepoSettingsTab, ToastKind};
use gpui_kit::{AsyncApp, Context, WeakEntity, Window};

impl PathFinderApp {
    pub fn flush_global_config_inputs(&mut self, cx: &Context<Self>) {
        let v1 = self.modal_input_1.read(cx).value().to_string();
        let v2 = self.modal_input_2.read(cx).value().to_string();
        let d = &mut self.global_config_draft;
        match self.global_config_tab {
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

    pub fn sync_global_config_inputs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let d = &self.global_config_draft;
        let (v1, v2) = match self.global_config_tab {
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

    pub fn switch_global_config_tab(
        &mut self,
        next: RepoSettingsTab,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.global_config_tab == next {
            return;
        }
        self.flush_global_config_inputs(cx);
        self.global_config_tab = next;
        self.sync_global_config_inputs(window, cx);
        cx.notify();
    }

    pub fn save_global_config_draft_async(&mut self, close_modal: bool, cx: &mut Context<Self>) {
        self.flush_global_config_inputs(cx);
        let updates = self
            .global_config_draft
            .diff_updates(&self.global_config_initial);
        if updates.is_empty() {
            if close_modal {
                self.modal = ActiveModal::None;
                cx.notify();
            }
            return;
        }
        let runner = self.runner.clone();
        let busy = self.t("busy.loading_config").to_string();
        let ok_msg = self.t("repo_settings.saved_toast").to_string();
        self.begin_job(busy, cx);
        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let res = cx
                    .background_executor()
                    .spawn(async move {
                        let cwd = std::env::temp_dir();
                        for (k, val_opt) in updates {
                            match val_opt {
                                Some(v) => {
                                    runner.run(&pathfinder_git::GitCommandSpec::new(
                                        &cwd,
                                        ["config", "--global", k, &v],
                                    ))?;
                                }
                                None => {
                                    let _ = runner.run_raw(&pathfinder_git::GitCommandSpec::new(
                                        &cwd,
                                        ["config", "--global", "--unset", k],
                                    ));
                                }
                            }
                        }
                        Ok::<(), pathfinder_git::GitError>(())
                    })
                    .await;
                let _ = this.update(cx, |app, cx| {
                    app.end_job(cx);
                    match res {
                        Ok(()) => {
                            app.global_config_initial = app.global_config_draft.clone();
                            if close_modal {
                                app.modal = ActiveModal::None;
                            }
                            app.notify_toast(ToastKind::Success, ok_msg, cx);
                        }
                        Err(e) => app.notify_toast(ToastKind::Error, e.to_string(), cx),
                    }
                });
            },
        )
        .detach();
    }
}
