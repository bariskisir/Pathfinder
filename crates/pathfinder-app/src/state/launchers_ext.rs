use crate::state::{PathFinderApp, ToastKind};
use gpui_kit::Context;
use pathfinder_core::platform;

impl PathFinderApp {
    pub fn open_selected_file_default(&mut self, cx: &mut Context<Self>) {
        self.open_menu = None;
        let Some(full) = self.selected_file_full_path(cx) else {
            return;
        };
        if let Err(e) = platform::open_file_default(&full) {
            self.notify_toast(ToastKind::Error, e.to_string(), cx);
        }
    }

    pub fn reveal_selected_in_explorer(&mut self, cx: &mut Context<Self>) {
        self.open_in_explorer(cx);
    }

    pub fn open_repo_in_explorer(&mut self, cx: &mut Context<Self>) {
        self.open_menu = None;
        if let Some(tab) = self.active_tab()
            && let Err(e) = platform::open_in_file_manager(tab.repo.root())
        {
            self.notify_toast(ToastKind::Error, e.to_string(), cx);
        }
    }

    pub fn open_in_powershell(&mut self, cx: &mut Context<Self>) {
        self.open_menu = None;
        if let Some(tab) = self.active_tab()
            && let Err(e) = platform::open_in_powershell(tab.repo.root())
        {
            self.notify_toast(ToastKind::Error, e.to_string(), cx);
        }
    }

    pub fn open_in_git_bash(&mut self, cx: &mut Context<Self>) {
        self.open_menu = None;
        let git_exe = self.runner.git_executable().to_path_buf();
        if let Some(tab) = self.active_tab()
            && let Err(e) = platform::open_in_git_bash(tab.repo.root(), &git_exe)
        {
            self.notify_toast(ToastKind::Error, e.to_string(), cx);
        }
    }

    pub fn open_selected_file_in_editor(&mut self, cx: &mut Context<Self>) {
        self.open_menu = None;
        let Some(full) = self.selected_file_full_path(cx) else {
            return;
        };
        if let Err(e) = platform::open_in_editor(&full) {
            self.notify_toast(ToastKind::Error, e.to_string(), cx);
        }
    }

    fn selected_file_full_path(&mut self, cx: &mut Context<Self>) -> Option<std::path::PathBuf> {
        let target = self
            .active_tab()
            .and_then(|tab| tab.selected_files.first().map(|p| tab.repo.root().join(p)));
        if target.is_none() {
            let msg = self.t("toast.select_file_first").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
        }
        target
    }
}
