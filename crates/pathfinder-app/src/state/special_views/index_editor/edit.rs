use crate::state::special_views::file_compare::inline::{
    clamp_char_boundary, join_lines_keep_meta, split_lines_keep_meta,
};
use crate::state::special_views::file_compare::inline_keys::{click_x_to_col, first_non_ws_col};
use crate::state::{ActiveSpecialView, PathFinderApp};
use gpui_kit::component::input::Position;
use gpui_kit::{Context, KeyDownEvent, Window, point, px};

struct IeInlineCursor {
    line_idx: usize,
    explicit_col: Option<u32>,
    click_x: Option<f32>,
    scroll_x: f32,
    focus: bool,
}

impl PathFinderApp {
    /// Activates in-place live editing on the clicked line inside the center Index pane.
    pub(crate) fn start_index_editor_edit_at_line_x(
        &mut self,
        target_line_1based: Option<usize>,
        click_x: Option<f32>,
        scroll_x: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(fallback_line) = self.active_tab().and_then(|t| {
            let ActiveSpecialView::IndexEditor {
                doc,
                current_change_idx,
                ..
            } = &t.special_view
            else {
                return None;
            };
            Some(
                doc.changes
                    .get(*current_change_idx)
                    .map_or(1, |c| c.index_line_1based),
            )
        }) else {
            return;
        };
        let line_idx = target_line_1based
            .unwrap_or(fallback_line)
            .saturating_sub(1);
        self.load_ie_inline_line_inner(
            IeInlineCursor {
                line_idx,
                explicit_col: None,
                click_x,
                scroll_x,
                focus: true,
            },
            window,
            cx,
        );
        cx.notify();
    }

    pub(crate) fn load_ie_inline_line_at(
        &mut self,
        line_idx: usize,
        col: u32,
        focus: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.load_ie_inline_line_inner(
            IeInlineCursor {
                line_idx,
                explicit_col: Some(col),
                click_x: None,
                scroll_x: 0.0,
                focus,
            },
            window,
            cx,
        );
    }

    fn load_ie_inline_line_inner(
        &mut self,
        cursor: IeInlineCursor,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let IeInlineCursor {
            line_idx,
            explicit_col,
            click_x,
            scroll_x,
            focus,
        } = cursor;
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
        self.index_editor_editing_line = Some(idx);
        self.syncing_ie_editor = true;
        self.index_editor_line_input.update(cx, |s, cx| {
            s.set_value(text, window, cx);
            if scroll_x > 0.0 {
                s.set_scroll_offset(point(px(-scroll_x), px(0.0)), cx);
            }
            s.set_cursor_position(Position::new(0, clamped_col), window, cx);
            if focus {
                s.focus(window, cx);
            }
        });
        self.syncing_ie_editor = false;
    }

    pub(crate) fn on_index_editor_inline_line_changed(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.syncing_ie_editor {
            return;
        }
        let Some(edit_idx) = self.index_editor_editing_line else {
            return;
        };
        let new_line = self.index_editor_line_input.read(cx).value().to_string();
        let full = self.code_editor_input.read(cx).value().to_string();
        let (mut lines, eol, trailing_nl) = split_lines_keep_meta(&full);
        if edit_idx >= lines.len() {
            return;
        }
        lines[edit_idx] = new_line;
        let updated = join_lines_keep_meta(&lines, eol, trailing_nl);
        self.syncing_ie_editor = true;
        self.code_editor_input
            .update(cx, |s, cx| s.set_value(updated.clone(), window, cx));
        self.syncing_ie_editor = false;
        self.recompute_index_editor_live_doc(&updated, cx);
    }

    pub(crate) fn on_index_editor_full_editor_changed(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.syncing_ie_editor {
            return;
        }
        let is_ie = self
            .active_tab()
            .is_some_and(|t| matches!(t.special_view, ActiveSpecialView::IndexEditor { .. }));
        if !is_ie {
            return;
        }
        let updated = self.code_editor_input.read(cx).value().to_string();
        if let Some(idx) = self.index_editor_editing_line {
            self.load_ie_inline_line_at(idx, 0, false, window, cx);
        }
        self.recompute_index_editor_live_doc(&updated, cx);
    }

    pub(crate) fn on_index_editor_inline_enter(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(edit_idx) = self.index_editor_editing_line else {
            return;
        };
        let (cur_line, cursor_byte) = {
            let inp = self.index_editor_line_input.read(cx);
            (inp.value().to_string(), inp.cursor())
        };
        let split_at = clamp_char_boundary(&cur_line, cursor_byte);
        let (before, after) = cur_line.split_at(split_at);
        let full = self.code_editor_input.read(cx).value().to_string();
        let (mut lines, eol, trailing_nl) = split_lines_keep_meta(&full);
        if edit_idx >= lines.len() {
            return;
        }
        lines[edit_idx] = before.to_string();
        lines.insert(edit_idx + 1, after.to_string());
        let updated = join_lines_keep_meta(&lines, eol, trailing_nl || lines.len() > 1);
        self.syncing_ie_editor = true;
        self.code_editor_input
            .update(cx, |s, cx| s.set_value(updated.clone(), window, cx));
        self.syncing_ie_editor = false;
        self.load_ie_inline_line_at(edit_idx + 1, 0, true, window, cx);
        self.recompute_index_editor_live_doc(&updated, cx);
    }

    pub(crate) fn handle_index_editor_inline_key(
        &mut self,
        evt: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(edit_idx) = self.index_editor_editing_line else {
            return;
        };
        match evt.keystroke.key.as_str() {
            "up" if edit_idx > 0 => {
                cx.stop_propagation();
                let col = self
                    .index_editor_line_input
                    .read(cx)
                    .cursor_position()
                    .character;
                self.load_ie_inline_line_at(edit_idx - 1, col, true, window, cx);
                cx.notify();
            }
            "down" => {
                cx.stop_propagation();
                let col = self
                    .index_editor_line_input
                    .read(cx)
                    .cursor_position()
                    .character;
                self.load_ie_inline_line_at(edit_idx + 1, col, true, window, cx);
                cx.notify();
            }
            "backspace" if edit_idx > 0 && self.index_editor_line_input.read(cx).cursor() == 0 => {
                cx.stop_propagation();
                let full = self.code_editor_input.read(cx).value().to_string();
                let (mut lines, eol, trailing_nl) = split_lines_keep_meta(&full);
                if edit_idx < lines.len() {
                    let cur = lines.remove(edit_idx);
                    let join_col = lines[edit_idx - 1].chars().count() as u32;
                    lines[edit_idx - 1].push_str(&cur);
                    let updated = join_lines_keep_meta(&lines, eol, trailing_nl);
                    self.syncing_ie_editor = true;
                    self.code_editor_input
                        .update(cx, |s, cx| s.set_value(updated.clone(), window, cx));
                    self.syncing_ie_editor = false;
                    self.load_ie_inline_line_at(edit_idx - 1, join_col, true, window, cx);
                    self.recompute_index_editor_live_doc(&updated, cx);
                }
            }
            "tab" => {
                cx.stop_propagation();
                let (cur_line, cursor_byte) = {
                    let inp = self.index_editor_line_input.read(cx);
                    (inp.value().to_string(), inp.cursor())
                };
                let split_at = clamp_char_boundary(&cur_line, cursor_byte);
                let mut next = String::with_capacity(cur_line.len() + 4);
                next.push_str(&cur_line[..split_at]);
                next.push_str("    ");
                next.push_str(&cur_line[split_at..]);
                let col = next[..split_at + 4].chars().count() as u32;
                let full = self.code_editor_input.read(cx).value().to_string();
                let (mut lines, eol, trailing_nl) = split_lines_keep_meta(&full);
                if edit_idx < lines.len() {
                    lines[edit_idx] = next;
                    let updated = join_lines_keep_meta(&lines, eol, trailing_nl);
                    self.syncing_ie_editor = true;
                    self.code_editor_input
                        .update(cx, |s, cx| s.set_value(updated.clone(), window, cx));
                    self.syncing_ie_editor = false;
                    self.load_ie_inline_line_at(edit_idx, col, true, window, cx);
                    self.recompute_index_editor_live_doc(&updated, cx);
                }
            }
            "escape" => {
                cx.stop_propagation();
                self.index_editor_editing_line = None;
                self.focus_special_view_root(window, cx);
                cx.notify();
            }
            _ => {}
        }
    }
}
