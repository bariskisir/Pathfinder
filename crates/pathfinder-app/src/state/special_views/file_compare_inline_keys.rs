use super::file_compare_inline::{
    clamp_char_boundary, join_lines_keep_meta, split_lines_keep_meta,
};
use crate::state::PathFinderApp;
use gpui_kit::{Context, KeyDownEvent, Window};

impl PathFinderApp {
    /// Splits the active inline-edited line on Enter and advances focus to the new line.
    pub(crate) fn on_file_compare_inline_enter(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(edit_idx) = self.file_compare_editing_line else {
            return;
        };
        let (cur_line, cursor_byte) = {
            let inp = self.file_compare_line_input.read(cx);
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
        self.syncing_fc_editor = true;
        self.code_editor_input
            .update(cx, |s, cx| s.set_value(updated.clone(), window, cx));
        self.syncing_fc_editor = false;
        self.load_inline_line_at(edit_idx + 1, 0, true, window, cx);
        self.recompute_file_compare_live_diff(&updated, cx);
    }

    /// Handles Up/Down line transitions, Backspace line join at column 0, and Escape blur.
    pub(crate) fn handle_file_compare_inline_key(
        &mut self,
        evt: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(edit_idx) = self.file_compare_editing_line else {
            return;
        };
        match evt.keystroke.key.as_str() {
            "up" if edit_idx > 0 => {
                cx.stop_propagation();
                let col = self
                    .file_compare_line_input
                    .read(cx)
                    .cursor_position()
                    .character;
                self.load_inline_line_at(edit_idx - 1, col, true, window, cx);
                cx.notify();
            }
            "down" => {
                cx.stop_propagation();
                let col = self
                    .file_compare_line_input
                    .read(cx)
                    .cursor_position()
                    .character;
                self.load_inline_line_at(edit_idx + 1, col, true, window, cx);
                cx.notify();
            }
            "backspace" if edit_idx > 0 && self.file_compare_line_input.read(cx).cursor() == 0 => {
                cx.stop_propagation();
                let full = self.code_editor_input.read(cx).value().to_string();
                let (mut lines, eol, trailing_nl) = split_lines_keep_meta(&full);
                if edit_idx < lines.len() {
                    let cur = lines.remove(edit_idx);
                    let join_col = lines[edit_idx - 1].chars().count() as u32;
                    lines[edit_idx - 1].push_str(&cur);
                    let updated = join_lines_keep_meta(&lines, eol, trailing_nl);
                    self.syncing_fc_editor = true;
                    self.code_editor_input
                        .update(cx, |s, cx| s.set_value(updated.clone(), window, cx));
                    self.syncing_fc_editor = false;
                    self.load_inline_line_at(edit_idx - 1, join_col, true, window, cx);
                    self.recompute_file_compare_live_diff(&updated, cx);
                }
            }
            "escape" => {
                cx.stop_propagation();
                self.file_compare_editing_line = None;
                window.focus(&self.focus_handle, cx);
                cx.notify();
            }
            _ => {}
        }
    }
}
