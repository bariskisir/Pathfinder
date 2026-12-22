use super::inline_keys::{click_x_to_col, first_non_ws_col};
use crate::state::{ActiveSpecialView, PathFinderApp};
use crate::ui::views::overview_ruler::compute_diff_overview_ruler;
use gpui_kit::component::input::Position;
use gpui_kit::{Context, Window, point, px};
use pathfinder_git::diff_texts_in_memory;
use std::rc::Rc;

pub(in crate::state::special_views) fn split_lines_keep_meta(
    text: &str,
) -> (Vec<String>, &'static str, bool) {
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let trailing_nl = text.ends_with('\n');
    let mut lines: Vec<String> = text
        .lines()
        .map(|l| l.strip_suffix('\r').unwrap_or(l).to_string())
        .collect();
    if lines.is_empty() {
        lines.push(String::new());
    }
    (lines, eol, trailing_nl)
}

pub(in crate::state::special_views) fn join_lines_keep_meta(
    lines: &[String],
    eol: &str,
    trailing_nl: bool,
) -> String {
    let mut out = lines.join(eol);
    if trailing_nl && !out.is_empty() {
        out.push_str(eol);
    }
    out
}

pub(in crate::state::special_views) fn clamp_char_boundary(s: &str, idx: usize) -> usize {
    let mut b = idx.min(s.len());
    while b > 0 && !s.is_char_boundary(b) {
        b -= 1;
    }
    b
}

impl PathFinderApp {
    /// Recomputes live in-memory `FileDiff` + `OverviewRuler` from `(left_content, live_right)`
    /// so syntax colors, soft diff tints, Bezier connectors, and ruler update on every keystroke.
    pub(crate) fn recompute_file_compare_live_diff(
        &mut self,
        live_right: &str,
        cx: &mut Context<Self>,
    ) {
        let word_level = self.settings.word_level_diff;
        let max_lines = self.settings.max_diff_lines;
        let ctx_cfg = self.settings.diff_context_lines as usize;
        if let Some(tab) = self.active_tab_mut()
            && let ActiveSpecialView::FileCompare {
                path,
                left_content,
                diffs,
                compact,
                overview_ruler,
                ..
            } = &mut tab.special_view
        {
            let ctx = if *compact { ctx_cfg } else { 100_000 };
            let next_diffs =
                diff_texts_in_memory(path, left_content, live_right, ctx, word_level, max_lines);
            let next_ruler = compute_diff_overview_ruler(next_diffs.first());
            *diffs = next_diffs;
            *overview_ruler = Rc::new(next_ruler);
        }
        cx.notify();
    }

    pub(crate) fn load_inline_line_at(
        &mut self,
        line_idx: usize,
        col: u32,
        focus: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.load_inline_line_inner(line_idx, Some(col), None, 0.0, focus, window, cx);
    }

    pub(crate) fn load_inline_line_at_x(
        &mut self,
        line_idx: usize,
        click_x: Option<f32>,
        scroll_x: f32,
        focus: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.load_inline_line_inner(line_idx, None, click_x, scroll_x, focus, window, cx);
    }

    #[allow(clippy::too_many_arguments)]
    fn load_inline_line_inner(
        &mut self,
        line_idx: usize,
        explicit_col: Option<u32>,
        click_x: Option<f32>,
        scroll_x: f32,
        focus: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let full = self.code_editor_input.read(cx).value().to_string();
        let (lines, _, _) = split_lines_keep_meta(&full);
        let idx = line_idx.min(lines.len().saturating_sub(1));
        let text = lines[idx].clone();
        let raw_col = if let Some(c) = explicit_col {
            c
        } else if let Some(x) = click_x {
            click_x_to_col(&text, x, window)
        } else {
            first_non_ws_col(&text)
        };
        let clamped_col = raw_col.min(text.chars().count() as u32);
        self.file_compare_editing_line = Some(idx);
        self.syncing_fc_editor = true;
        self.file_compare_line_input.update(cx, |s, cx| {
            s.set_value(text, window, cx);
            if scroll_x > 0.0 {
                s.set_scroll_offset(point(px(-scroll_x), px(0.0)), cx);
            }
            s.set_cursor_position(Position::new(0, clamped_col), window, cx);
            if focus {
                s.focus(window, cx);
            }
        });
        self.syncing_fc_editor = false;
    }

    pub(crate) fn on_file_compare_inline_line_changed(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.syncing_fc_editor {
            return;
        }
        let Some(edit_idx) = self.file_compare_editing_line else {
            return;
        };
        let new_line = self.file_compare_line_input.read(cx).value().to_string();
        let full = self.code_editor_input.read(cx).value().to_string();
        let (mut lines, eol, trailing_nl) = split_lines_keep_meta(&full);
        if edit_idx >= lines.len() {
            return;
        }
        lines[edit_idx] = new_line;
        let updated = join_lines_keep_meta(&lines, eol, trailing_nl);
        self.syncing_fc_editor = true;
        self.code_editor_input
            .update(cx, |s, cx| s.set_value(updated.clone(), window, cx));
        self.syncing_fc_editor = false;
        self.recompute_file_compare_live_diff(&updated, cx);
    }

    pub(crate) fn on_file_compare_full_editor_changed(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.syncing_fc_editor {
            return;
        }
        let is_fc_edit = self.active_tab().is_some_and(|t| {
            matches!(
                t.special_view,
                ActiveSpecialView::FileCompare {
                    editing_right: true,
                    ..
                }
            )
        });
        if !is_fc_edit {
            return;
        }
        let updated = self.code_editor_input.read(cx).value().to_string();
        if let Some(idx) = self.file_compare_editing_line {
            self.load_inline_line_at(idx, 0, false, window, cx);
        }
        self.recompute_file_compare_live_diff(&updated, cx);
    }
}
