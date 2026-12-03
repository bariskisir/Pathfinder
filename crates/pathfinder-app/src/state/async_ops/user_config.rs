use crate::state::{ActiveModal, PathFinderApp, PrefsTab, RepoSettingsDraft, RepoSettingsTab};
use gpui_kit::{AppContext, AsyncApp, Context, WeakEntity, Window};

impl PathFinderApp {
    /// Opens Repository Settings directly on a chosen tab (e.g. `RawConfig`).
    pub fn open_repo_settings_tab_modal(
        &mut self,
        initial_tab: RepoSettingsTab,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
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
                        app.repo_settings_tab = initial_tab;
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

    /// Loads global user `~/.gitconfig` entries and opens `UserGitConfig` modal or `PrefsTab::GitConfig`.
    pub fn open_user_git_config_modal(
        &mut self,
        in_prefs: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_menu = None;
        self.context_menu = None;
        let runner = self.runner.clone();
        let repo_opt = self.active_tab().map(|t| t.repo.clone());
        let wh = window.window_handle();
        let busy = self.t("busy.loading_config").to_string();
        self.begin_job(busy, cx);

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let entries = cx
                    .background_executor()
                    .spawn(async move {
                        if let Some(repo) = repo_opt {
                            repo.config_list_global().unwrap_or_default()
                        } else {
                            let spec = pathfinder_git::GitCommandSpec::new(
                                std::env::temp_dir(),
                                ["config", "--global", "--list", "-z"],
                            )
                            .silent();
                            runner
                                .run_raw(&spec)
                                .ok()
                                .filter(|o| o.success)
                                .map(|o| parse_z_config(&o.stdout))
                                .unwrap_or_default()
                        }
                    })
                    .await;
                let _ = cx.update_window(wh, |_, window, cx| {
                    let _ = this.update(cx, |app, cx| {
                        app.end_job(cx);
                        let draft = RepoSettingsDraft::from_entries(&entries, None, None);
                        app.global_config_entries = entries.clone();
                        app.global_config_tab = RepoSettingsTab::User;
                        app.global_config_initial = draft.clone();
                        app.global_config_draft = draft;
                        if in_prefs {
                            app.modal = ActiveModal::Preferences(PrefsTab::GitConfig);
                        } else {
                            app.modal = ActiveModal::UserGitConfig { entries };
                        }
                        app.sync_global_config_inputs(window, cx);
                        cx.notify();
                    });
                });
            },
        )
        .detach();
    }
}

fn parse_z_config(raw: &[u8]) -> Vec<pathfinder_git::ConfigEntry> {
    raw.split(|&b| b == 0)
        .filter_map(|tok| {
            let s = String::from_utf8_lossy(tok);
            let (k, v) = s.split_once('\n')?;
            Some(pathfinder_git::ConfigEntry {
                key: k.to_string(),
                value: v.to_string(),
            })
        })
        .collect()
}
