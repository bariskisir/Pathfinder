use crate::state::PathFinderApp;
use gpui_kit::Context;

impl PathFinderApp {
    pub fn cycle_diff_context_lines(&mut self, cx: &mut Context<Self>) {
        self.settings.diff_context_lines = match self.settings.diff_context_lines {
            1 => 3,
            3 => 5,
            5 => 10,
            _ => 1,
        };
        self.refresh_diff_options(cx);
    }

    pub fn toggle_ignore_whitespace(&mut self, cx: &mut Context<Self>) {
        self.settings.ignore_whitespace = !self.settings.ignore_whitespace;
        self.refresh_diff_options(cx);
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

    fn refresh_diff_options(&mut self, cx: &mut Context<Self>) {
        self.persist_settings();
        self.reload_active_diff_async(cx);
        self.reload_selected_commit_file_if_open(cx);
        cx.notify();
    }
}
