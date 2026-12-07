use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use gpui_kit::{Context, Window};
use pathfinder_core::{ExternalTool, ToolContext, platform};
use std::path::Path;

impl PathFinderApp {
    pub fn cycle_diff_context_lines(&mut self, cx: &mut Context<Self>) {
        self.settings.diff_context_lines = match self.settings.diff_context_lines {
            1 => 3,
            3 => 5,
            5 => 10,
            _ => 1,
        };
        self.persist_settings();
        self.reload_active_diff_async(cx);
        self.reload_selected_commit_file_if_open(cx);
        cx.notify();
    }

    pub fn toggle_ignore_whitespace(&mut self, cx: &mut Context<Self>) {
        self.settings.ignore_whitespace = !self.settings.ignore_whitespace;
        self.persist_settings();
        self.reload_active_diff_async(cx);
        self.reload_selected_commit_file_if_open(cx);
        cx.notify();
    }

    pub fn toggle_diff_line(&mut self, hunk_idx: usize, line_idx: usize, cx: &mut Context<Self>) {
        if let Some(tab) = self.active_tab_mut() {
            let key = (hunk_idx, line_idx);
            if !tab.selected_diff_lines.remove(&key) {
                tab.selected_diff_lines.insert(key);
            }
        }
        cx.notify();
    }

    pub fn open_modal_with_defaults(
        &mut self,
        modal: ActiveModal,
        p1: (&str, &str),
        p2: (&str, &str),
        p3: (&str, &str),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_menu = None;
        self.menu_scroll_offset = 0;
        self.context_menu = None;
        self.context_menu_scroll_offset = 0;
        self.modal_input_1
            .update(cx, |s, cx| s.set_value(p1.1, window, cx));
        self.modal_input_2
            .update(cx, |s, cx| s.set_value(p2.1, window, cx));
        self.modal_input_3
            .update(cx, |s, cx| s.set_value(p3.1, window, cx));
        let _ = (p1.0, p2.0, p3.0);
        self.modal = modal;
        cx.notify();
    }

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

    pub fn open_repo_bookmark(&mut self, path: &Path, cx: &mut Context<Self>) {
        if let Err(e) = self.open_repository_path(path.to_path_buf(), cx) {
            self.notify_toast(ToastKind::Error, e.to_string(), cx);
        }
    }

    pub fn select_commit_in_active_tab(&mut self, hash: String, cx: &mut Context<Self>) {
        self.select_commit_single(hash, cx);
    }
}
