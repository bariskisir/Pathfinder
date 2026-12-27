use crate::git::{FileDiff, PartialPatchAction};
use crate::state::PathFinderApp;
use crate::state::{ActiveModal, ActiveSpecialView};
use gpui_kit::Context;

impl PathFinderApp {
    pub fn stage_diff_lines(&mut self, hunk_idx: usize, lines: Vec<usize>, cx: &mut Context<Self>) {
        if lines.is_empty() {
            return;
        }
        let Some(fd) = self.active_tab().and_then(|t| t.current_diffs.first().cloned()) else {
            return;
        };
        let busy = self.t("busy.staging").to_string();
        let ok = self.t("toast.staged_lines").to_string();
        self.run_async_git_op(busy, ok, move |repo| repo.stage_lines(&fd, hunk_idx, &lines), cx);
    }

    pub fn unstage_diff_lines(&mut self, hunk_idx: usize, lines: Vec<usize>, cx: &mut Context<Self>) {
        if lines.is_empty() {
            return;
        }
        let Some(fd) = self.active_tab().and_then(|t| t.current_diffs.first().cloned()) else {
            return;
        };
        let busy = self.t("busy.unstaging").to_string();
        let ok = self.t("toast.unstaged_lines").to_string();
        self.run_async_git_op(busy, ok, move |repo| repo.unstage_lines(&fd, hunk_idx, &lines), cx);
    }

    pub fn discard_diff_lines(&mut self, hunk_idx: usize, lines: Vec<usize>, cx: &mut Context<Self>) {
        self.apply_lines(
            lines.into_iter().map(|l| (hunk_idx, l)).collect(),
            PartialPatchAction::Discard,
            false,
            cx,
        );
    }

    fn line_diff(&self, compare: bool) -> Option<&FileDiff> {
        let tab = self.active_tab()?;
        if compare {
            let ActiveSpecialView::FileCompare { diffs, .. } = &tab.special_view else {
                return None;
            };
            diffs.first()
        } else {
            tab.current_diffs.first()
        }
    }

    pub(crate) fn apply_lines(
        &mut self,
        lines: Vec<(usize, usize)>,
        action: PartialPatchAction,
        compare: bool,
        cx: &mut Context<Self>,
    ) {
        if lines.is_empty() {
            return;
        }
        let Some(origin) = self.active_session() else {
            return;
        };
        let Some(diff) = self.line_diff(compare).cloned() else {
            return;
        };
        if action == PartialPatchAction::Discard && self.settings.confirm_before_discard {
            self.modal = ActiveModal::DiscardLines { diff: std::rc::Rc::new(diff), lines, origin, compare };
            if compare {
                self.activate_main_window(cx);
            }
            cx.notify();
        } else {
            self.run_line_action(diff, lines, action, compare, cx);
        }
    }

    pub(crate) fn confirm_line_discard(&mut self, cx: &mut Context<Self>) {
        let ActiveModal::DiscardLines { diff, lines, origin, compare } = self.modal.clone() else {
            return;
        };
        self.modal = ActiveModal::None;
        cx.notify();
        if self.active_session() == Some(origin) && self.line_diff(compare) == Some(diff.as_ref()) {
            self.run_line_action((*diff).clone(), lines, PartialPatchAction::Discard, compare, cx);
        }
    }

    fn run_line_action(
        &mut self,
        diff: FileDiff,
        lines: Vec<(usize, usize)>,
        action: PartialPatchAction,
        compare: bool,
        cx: &mut Context<Self>,
    ) {
        let (busy, ok) = match action {
            PartialPatchAction::Stage => ("busy.staging", "toast.staged_lines"),
            PartialPatchAction::Unstage => ("busy.unstaging", "toast.unstaged_lines"),
            PartialPatchAction::Discard => ("busy.discarding", "toast.discarded_lines"),
        };
        self.run_async_git_op_with_callback(
            self.t(busy).to_owned(),
            self.t(ok).to_owned(),
            move |repo| repo.apply_selected_lines(&diff, &lines, action),
            if compare { Some(Box::new(Self::reload_file_compare_async)) } else { None },
            cx,
        );
    }
}
