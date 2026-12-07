use crate::state::{ActiveSpecialView, PathFinderApp};
use gpui_kit::Context;

impl PathFinderApp {
    pub fn file_compare_stage_hunk(&mut self, hunk_idx: usize, cx: &mut Context<Self>) {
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
        let ok = self.t("toast.staged_hunk").to_string();
        self.run_async_git_op_with_callback(
            busy,
            ok,
            move |repo| repo.stage_hunk(&fd, hunk_idx),
            Some(Box::new(
                crate::state::PathFinderApp::reload_file_compare_async,
            )),
            cx,
        );
    }

    pub fn file_compare_unstage_hunk(&mut self, hunk_idx: usize, cx: &mut Context<Self>) {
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
        let ok = self.t("toast.unstaged_hunk").to_string();
        self.run_async_git_op_with_callback(
            busy,
            ok,
            move |repo| repo.unstage_hunk(&fd, hunk_idx),
            Some(Box::new(
                crate::state::PathFinderApp::reload_file_compare_async,
            )),
            cx,
        );
    }

    pub fn file_compare_revert_hunk(&mut self, hunk_idx: usize, cx: &mut Context<Self>) {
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
        let ok = self.t("toast.discarded_hunk").to_string();
        self.run_async_git_op_with_callback(
            busy,
            ok,
            move |repo| repo.discard_hunk(&fd, hunk_idx),
            Some(Box::new(
                crate::state::PathFinderApp::reload_file_compare_async,
            )),
            cx,
        );
    }

    pub fn file_compare_stage_file(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.active_tab().and_then(|t| {
            if let ActiveSpecialView::FileCompare { path, .. } = &t.special_view {
                Some(path.clone())
            } else {
                None
            }
        }) else {
            return;
        };
        let busy = self.t("busy.staging").to_string();
        let ok = self.t("toast.staged_files").to_string();
        self.run_async_git_op_with_callback(
            busy,
            ok,
            move |repo| repo.stage_files(&[path]),
            Some(Box::new(
                crate::state::PathFinderApp::reload_file_compare_async,
            )),
            cx,
        );
    }

    pub fn file_compare_unstage_file(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.active_tab().and_then(|t| {
            if let ActiveSpecialView::FileCompare { path, .. } = &t.special_view {
                Some(path.clone())
            } else {
                None
            }
        }) else {
            return;
        };
        let busy = self.t("busy.unstaging").to_string();
        let ok = self.t("toast.unstaged_files").to_string();
        self.run_async_git_op_with_callback(
            busy,
            ok,
            move |repo| repo.unstage_files(&[path]),
            Some(Box::new(
                crate::state::PathFinderApp::reload_file_compare_async,
            )),
            cx,
        );
    }
}
