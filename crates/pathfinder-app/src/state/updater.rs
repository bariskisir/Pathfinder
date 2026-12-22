use crate::state::{ActiveModal, PathFinderApp, ToastKind, UpdateUiState};
use gpui_kit::Context;
use pathfinder_updater::{ReleaseInfo, TargetPlatform, UpdateCheckResult, UpdateConfig};

impl PathFinderApp {
    /// Opens the GitHub Releases page for manual download (used on Linux and macOS).
    pub fn open_release_page(&mut self, release: &ReleaseInfo, cx: &mut Context<Self>) {
        let url = release.releases_page_url(
            &self.settings.updates.repo_owner,
            &self.settings.updates.repo_name,
        );
        if let Err(err) = pathfinder_core::open_url(&url) {
            let msg = err.to_string();
            self.notify_toast(ToastKind::Error, msg, cx);
        } else {
            self.modal = ActiveModal::None;
            cx.notify();
        }
    }

    pub fn check_for_updates_async(&mut self, show_dialog: bool, cx: &mut Context<Self>) {
        self.open_menu = None;
        self.update_state = UpdateUiState::Checking;
        if show_dialog {
            self.modal = ActiveModal::UpdaterDialog;
        }
        let cfg = UpdateConfig {
            repo_owner: self.settings.updates.repo_owner.clone(),
            repo_name: self.settings.updates.repo_name.clone(),
            current_version: pathfinder_core::APP_VERSION.to_string(),
            include_prereleases: self.settings.updates.include_prereleases,
            ..Default::default()
        };

        cx.spawn(async move |weak, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { pathfinder_updater::check_for_updates(&cfg) })
                .await;

            let _ = weak.update(cx, |this, cx| {
                match result {
                    Ok(UpdateCheckResult::UpToDate { current, latest }) => {
                        this.update_state = UpdateUiState::UpToDate { current, latest };
                        if show_dialog {
                            let msg = this.t("toast.up_to_date").to_string();
                            this.notify_toast(ToastKind::Info, msg, cx);
                        }
                    }
                    Ok(UpdateCheckResult::UpdateAvailable(release)) => {
                        let ver = release.version.clone();
                        this.update_state = UpdateUiState::Available(release);
                        let msg = this.tf("toast.update_available", &[("version", &ver)]);
                        this.notify_toast(ToastKind::Info, msg, cx);
                    }
                    Err(e) => {
                        this.update_state = UpdateUiState::Error(e.to_string());
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn install_update_async(&mut self, release: ReleaseInfo, cx: &mut Context<Self>) {
        if !TargetPlatform::current().supports_auto_update() {
            self.open_release_page(&release, cx);
            return;
        }
        self.update_state = UpdateUiState::Installing;
        let cfg = UpdateConfig {
            repo_owner: self.settings.updates.repo_owner.clone(),
            repo_name: self.settings.updates.repo_name.clone(),
            current_version: pathfinder_core::APP_VERSION.to_string(),
            include_prereleases: self.settings.updates.include_prereleases,
            ..Default::default()
        };
        let ver = release.version.clone();
        let is_exe_setup = release.asset_name.to_ascii_lowercase().ends_with(".exe");

        cx.spawn(async move |weak, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { pathfinder_updater::install_update(&release, &cfg) })
                .await;

            let _ = weak.update(cx, |this, cx| {
                match result {
                    Ok(_) => {
                        this.update_state = UpdateUiState::InstalledPendingRestart { version: ver };
                        let msg = this.t("toast.update_installed").to_string();
                        this.notify_toast(ToastKind::Success, msg, cx);
                        if is_exe_setup && !cfg!(any(test, feature = "test-support")) {
                            this.persist_settings();
                            cx.quit();
                        }
                    }
                    Err(e) => {
                        let err_s = e.to_string();
                        this.update_state = UpdateUiState::Error(err_s.clone());
                        let msg = this.tf("toast.update_failed", &[("error", &err_s)]);
                        this.notify_toast(ToastKind::Error, msg, cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }
}
