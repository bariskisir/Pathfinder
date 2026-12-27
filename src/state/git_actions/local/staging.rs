use crate::state::{PathFinderApp, ToastKind};
use gpui_kit::Context;

impl PathFinderApp {
    pub fn stage_selected_files(&mut self, cx: &mut Context<Self>) {
        let Some(paths) = self.active_tab().map(|t| t.selected_files.clone()) else {
            return;
        };
        if paths.is_empty() {
            let msg = self.t("toast.select_file_first").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        }
        let busy = self.t("busy.staging").to_string();
        let ok = self.t("toast.staged_files").to_string();
        self.run_async_git_op(busy, ok, move |repo| repo.stage_files(&paths), cx);
    }

    pub fn unstage_selected_files(&mut self, cx: &mut Context<Self>) {
        let Some(paths) = self.active_tab().map(|t| t.selected_files.clone()) else {
            return;
        };
        if paths.is_empty() {
            let msg = self.t("toast.select_file_first").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        }
        let busy = self.t("busy.unstaging").to_string();
        let ok = self.t("toast.unstaged_files").to_string();
        self.run_async_git_op(busy, ok, move |repo| repo.unstage_files(&paths), cx);
    }

    pub fn stage_single_file(&mut self, path: String, cx: &mut Context<Self>) {
        let busy = self.t("busy.staging").to_string();
        let ok = self.t("toast.staged_files").to_string();
        self.run_async_git_op(busy, ok, move |repo| repo.stage_files(&[path]), cx);
    }

    pub fn unstage_single_file(&mut self, path: String, cx: &mut Context<Self>) {
        let busy = self.t("busy.unstaging").to_string();
        let ok = self.t("toast.unstaged_files").to_string();
        self.run_async_git_op(busy, ok, move |repo| repo.unstage_files(&[path]), cx);
    }

    pub fn stage_all(&mut self, cx: &mut Context<Self>) {
        let busy = self.t("busy.staging").to_string();
        let ok = self.t("toast.staged_all").to_string();
        self.run_async_git_op(busy, ok, |repo| repo.stage_all(), cx);
    }

    pub fn unstage_all(&mut self, cx: &mut Context<Self>) {
        let busy = self.t("busy.unstaging").to_string();
        let ok = self.t("toast.unstaged_all").to_string();
        self.run_async_git_op(busy, ok, |repo| repo.unstage_all(), cx);
    }

    #[cfg(test)]
    pub fn stage_hunk(&mut self, hunk_idx: usize, cx: &mut Context<Self>) {
        let Some(fd) = self.active_tab().and_then(|t| t.current_diffs.first().cloned()) else {
            return;
        };
        let busy = self.t("busy.staging").to_string();
        let ok = self.t("toast.staged_hunk").to_string();
        self.run_async_git_op(busy, ok, move |repo| repo.stage_hunk(&fd, hunk_idx), cx);
    }

    #[cfg(test)]
    pub fn unstage_hunk(&mut self, hunk_idx: usize, cx: &mut Context<Self>) {
        let Some(fd) = self.active_tab().and_then(|t| t.current_diffs.first().cloned()) else {
            return;
        };
        let busy = self.t("busy.unstaging").to_string();
        let ok = self.t("toast.unstaged_hunk").to_string();
        self.run_async_git_op(busy, ok, move |repo| repo.unstage_hunk(&fd, hunk_idx), cx);
    }

    pub fn apply_line_selection(&mut self, action: crate::git::PartialPatchAction, cx: &mut Context<Self>) {
        let Some(tab) = self.active_tab() else {
            return;
        };
        let lines = tab.selected_diff_lines.iter().copied().collect();
        self.apply_lines(lines, action, false, cx);
    }
}
