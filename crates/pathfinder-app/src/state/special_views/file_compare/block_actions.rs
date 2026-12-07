use crate::state::{ActiveSpecialView, PathFinderApp};
use gpui_kit::Context;

impl PathFinderApp {
    /// Stages a specific change block's lines from File Compare and reloads the compare view.
    pub fn file_compare_stage_lines(
        &mut self,
        hunk_idx: usize,
        lines: Vec<usize>,
        cx: &mut Context<Self>,
    ) {
        if lines.is_empty() {
            return;
        }
        let Some(fd) = self.active_tab().and_then(|t| {
            if let ActiveSpecialView::FileCompare { diffs, .. } = &t.special_view {
                diffs.first().cloned()
            } else {
                None
            }
        }) else {
            return;
        };
        let busy = self.t("busy.staging").to_string();
        let ok = self.t("toast.staged_lines").to_string();
        self.run_async_git_op_with_callback(
            busy,
            ok,
            move |repo| repo.stage_lines(&fd, hunk_idx, &lines),
            Some(Box::new(
                crate::state::PathFinderApp::reload_file_compare_async,
            )),
            cx,
        );
    }

    /// Unstages a specific change block's lines from File Compare and reloads the compare view.
    pub fn file_compare_unstage_lines(
        &mut self,
        hunk_idx: usize,
        lines: Vec<usize>,
        cx: &mut Context<Self>,
    ) {
        if lines.is_empty() {
            return;
        }
        let Some(fd) = self.active_tab().and_then(|t| {
            if let ActiveSpecialView::FileCompare { diffs, .. } = &t.special_view {
                diffs.first().cloned()
            } else {
                None
            }
        }) else {
            return;
        };
        let busy = self.t("busy.unstaging").to_string();
        let ok = self.t("toast.unstaged_lines").to_string();
        self.run_async_git_op_with_callback(
            busy,
            ok,
            move |repo| repo.unstage_lines(&fd, hunk_idx, &lines),
            Some(Box::new(
                crate::state::PathFinderApp::reload_file_compare_async,
            )),
            cx,
        );
    }

    /// Reverts/discards a specific change block's lines from File Compare and reloads the compare view.
    pub fn file_compare_revert_lines(
        &mut self,
        hunk_idx: usize,
        lines: Vec<usize>,
        cx: &mut Context<Self>,
    ) {
        if lines.is_empty() {
            return;
        }
        let Some(fd) = self.active_tab().and_then(|t| {
            if let ActiveSpecialView::FileCompare { diffs, .. } = &t.special_view {
                diffs.first().cloned()
            } else {
                None
            }
        }) else {
            return;
        };
        let busy = self.t("busy.discarding").to_string();
        let ok = self.t("toast.discarded_lines").to_string();
        self.run_async_git_op_with_callback(
            busy,
            ok,
            move |repo| repo.discard_lines(&fd, hunk_idx, &lines),
            Some(Box::new(
                crate::state::PathFinderApp::reload_file_compare_async,
            )),
            cx,
        );
    }
}
