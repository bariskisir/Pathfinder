use crate::state::PathFinderApp;
use gpui_kit::Context;

impl PathFinderApp {
    /// Stages a specific change block's line indices from the active Changes diff.
    pub fn stage_diff_lines(&mut self, hunk_idx: usize, lines: Vec<usize>, cx: &mut Context<Self>) {
        if lines.is_empty() {
            return;
        }
        let Some(fd) = self
            .active_tab()
            .and_then(|t| t.current_diffs.first().cloned())
        else {
            return;
        };
        let busy = self.t("busy.staging").to_string();
        let ok = self.t("toast.staged_lines").to_string();
        self.run_async_git_op(
            busy,
            ok,
            move |repo| repo.stage_lines(&fd, hunk_idx, &lines),
            cx,
        );
    }

    /// Unstages a specific change block's line indices from the active Changes diff.
    pub fn unstage_diff_lines(
        &mut self,
        hunk_idx: usize,
        lines: Vec<usize>,
        cx: &mut Context<Self>,
    ) {
        if lines.is_empty() {
            return;
        }
        let Some(fd) = self
            .active_tab()
            .and_then(|t| t.current_diffs.first().cloned())
        else {
            return;
        };
        let busy = self.t("busy.unstaging").to_string();
        let ok = self.t("toast.unstaged_lines").to_string();
        self.run_async_git_op(
            busy,
            ok,
            move |repo| repo.unstage_lines(&fd, hunk_idx, &lines),
            cx,
        );
    }

    /// Reverts/discards a specific change block's line indices in the working tree.
    pub fn discard_diff_lines(
        &mut self,
        hunk_idx: usize,
        lines: Vec<usize>,
        cx: &mut Context<Self>,
    ) {
        if lines.is_empty() {
            return;
        }
        let Some(fd) = self
            .active_tab()
            .and_then(|t| t.current_diffs.first().cloned())
        else {
            return;
        };
        let busy = self.t("busy.discarding").to_string();
        let ok = self.t("toast.discarded_lines").to_string();
        self.run_async_git_op(
            busy,
            ok,
            move |repo| repo.discard_lines(&fd, hunk_idx, &lines),
            cx,
        );
    }
}
