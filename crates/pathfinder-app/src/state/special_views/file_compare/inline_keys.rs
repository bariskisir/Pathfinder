use super::inline::{clamp_char_boundary, join_lines_keep_meta, split_lines_keep_meta};
use crate::state::PathFinderApp;
use gpui_kit::{Context, KeyDownEvent, SharedString, TextRun, Window, font, px};
use pathfinder_git::{DiffLineKind, FileDiff};

pub(in crate::state::special_views) fn first_non_ws_col(s: &str) -> u32 {
    s.chars()
        .position(|c| !c.is_whitespace())
        .unwrap_or_else(|| s.chars().count()) as u32
}

pub(in crate::state::special_views) fn click_x_to_col(
    text: &str,
    click_x: f32,
    window: &Window,
) -> u32 {
    if text.is_empty() || click_x <= 0.0 {
        return 0;
    }
    let font_size = window.rem_size() * 0.75;
    let run = TextRun {
        len: text.len(),
        font: font("Consolas"),
        color: gpui_kit::transparent_black(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let shaped = window.text_system().shape_line(
        SharedString::from(text.to_string()),
        font_size,
        &[run],
        None,
    );
    let byte_idx = shaped.closest_index_for_x(px(click_x)).min(text.len());
    let safe = clamp_char_boundary(text, byte_idx);
    text[..safe].chars().count() as u32
}

pub(super) fn active_change_right_line(
    diffs: &[FileDiff],
    current_change_idx: usize,
) -> Option<usize> {
    let fd = diffs.first()?;
    let (mut cluster_idx, mut first_found) = (0usize, None);
    for hunk in &fd.hunks {
        let mut in_cluster = false;
        for line in &hunk.lines {
            let changed = line.kind != DiffLineKind::Context;
            if changed && !in_cluster {
                let target = line
                    .new_lineno
                    .or(line.old_lineno)
                    .map(|n| n as usize)
                    .unwrap_or(1);
                first_found.get_or_insert(target);
                if cluster_idx == current_change_idx {
                    return Some(target);
                }
                cluster_idx += 1;
                in_cluster = true;
            } else if !changed {
                in_cluster = false;
            }
        }
    }
    first_found
}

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
            "tab" => {
                cx.stop_propagation();
                let (cur_line, cursor_byte) = {
                    let inp = self.file_compare_line_input.read(cx);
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
                    self.syncing_fc_editor = true;
                    self.code_editor_input
                        .update(cx, |s, cx| s.set_value(updated.clone(), window, cx));
                    self.syncing_fc_editor = false;
                    self.load_inline_line_at(edit_idx, col, true, window, cx);
                    self.recompute_file_compare_live_diff(&updated, cx);
                }
            }
            "escape" => {
                cx.stop_propagation();
                self.file_compare_editing_line = None;
                self.focus_special_view_root(window, cx);
                cx.notify();
            }
            _ => {}
        }
    }
}
