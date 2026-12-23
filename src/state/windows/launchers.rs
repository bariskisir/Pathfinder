use crate::foundation::{ExternalTool, ToolContext, platform};
use crate::state::{PathFinderApp, ToastKind};
use gpui_kit::Context;

impl PathFinderApp {
    pub fn open_external_url(&mut self, url: &str, cx: &mut Context<Self>) {
        if let Err(e) = platform::open_url(url) {
            self.notify_toast(ToastKind::Error, e.to_string(), cx);
        }
    }

    pub fn open_in_explorer(&mut self, cx: &mut Context<Self>) {
        self.open_menu = None;
        if let Some(tab) = self.active_tab() {
            let target = tab
                .selected_files
                .first()
                .map(|p| tab.repo.root().join(p))
                .unwrap_or_else(|| tab.repo.root().to_path_buf());
            if let Err(e) = platform::open_in_file_manager(&target) {
                self.notify_toast(ToastKind::Error, e.to_string(), cx);
            }
        }
    }

    pub fn open_in_terminal(&mut self, cx: &mut Context<Self>) {
        self.open_menu = None;
        if let Some(tab) = self.active_tab()
            && let Err(e) = platform::open_in_terminal(tab.repo.root())
        {
            self.notify_toast(ToastKind::Error, e.to_string(), cx);
        }
    }

    pub fn launch_external_tool(&mut self, tool: &ExternalTool, cx: &mut Context<Self>) {
        self.open_menu = None;
        let Some(tab) = self.active_tab() else { return };
        let rel = tab.selected_files.first().map(String::as_str);
        let full_file = rel.map(|r| tab.repo.root().join(r));
        let ctx = ToolContext {
            repo_path: tab.repo.root(),
            file_path: full_file.as_deref(),
            rel_file_path: rel,
            branch: tab.status.branch.head_name.as_deref(),
            commit_hash: tab.selected_commit_hash.as_deref(),
        };
        match tool.launch(&ctx) {
            Ok(()) => {
                let msg = self.tf("toast.launched_tool", &[("name", &tool.name)]);
                self.notify_toast(ToastKind::Info, msg, cx);
            }
            Err(e) => self.notify_toast(ToastKind::Error, format!("{}: {e}", tool.name), cx),
        }
    }

    pub fn open_selected_file_default(&mut self, cx: &mut Context<Self>) {
        self.open_menu = None;
        let Some(full) = self.selected_file_full_path(cx) else {
            return;
        };
        if let Err(e) = platform::open_file_default(&full) {
            self.notify_toast(ToastKind::Error, e.to_string(), cx);
        }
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
        let target = self.active_tab().and_then(|tab| tab.selected_files.first().map(|p| tab.repo.root().join(p)));
        if target.is_none() {
            let msg = self.t("toast.select_file_first").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
        }
        target
    }
}
