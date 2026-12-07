//! State actions powering the Changes pane hamburger menu (`≡`), inline diff Find / Go to Line,
//! and diff comparison options (`HEAD vs. Index`, `Index vs. Working Tree`, `Automatic`,
//! `Ignore Case`, `Ignore Line-Ending Changes`, `Detect Moves`, `Remember as Default`).

use crate::state::{PathFinderApp, ToastKind};
use gpui_kit::{Context, Window};
use pathfinder_core::DiffViewMode;
use pathfinder_git::{DiffScope, FileDiff, to_split_rows};

impl PathFinderApp {
    pub fn toggle_diff_ignore_case(&mut self, cx: &mut Context<Self>) {
        self.settings.diff_ignore_case = !self.settings.diff_ignore_case;
        self.persist_settings();
        self.reload_active_diff_async(cx);
        cx.notify();
    }

    pub fn toggle_diff_ignore_eol(&mut self, cx: &mut Context<Self>) {
        self.settings.diff_ignore_eol = !self.settings.diff_ignore_eol;
        self.persist_settings();
        self.reload_active_diff_async(cx);
        cx.notify();
    }

    pub fn toggle_diff_detect_moves(&mut self, cx: &mut Context<Self>) {
        self.settings.diff_detect_moves = !self.settings.diff_detect_moves;
        self.persist_settings();
        cx.notify();
    }

    pub fn toggle_diff_scope_automatic(&mut self, cx: &mut Context<Self>) {
        self.settings.diff_scope_automatic = !self.settings.diff_scope_automatic;
        self.persist_settings();
        if self.settings.diff_scope_automatic
            && let Some(tab) = self.active_tab_mut()
        {
            tab.diff_scope = DiffScope::WorkingTreeVsIndex;
        }
        self.reload_active_diff_async(cx);
        cx.notify();
    }

    pub fn set_explicit_diff_scope(&mut self, scope: DiffScope, cx: &mut Context<Self>) {
        self.settings.diff_scope_automatic = false;
        self.persist_settings();
        self.set_diff_scope(scope, cx);
    }

    pub fn open_changes_find(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.changes_menu_open = false;
        self.changes_goto_line_open = false;
        self.changes_lang_picker_open = false;
        self.changes_find_open = true;
        self.changes_find_input
            .update(cx, |s, cx| s.focus(window, cx));
        cx.notify();
    }

    pub fn open_changes_goto_line(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.changes_menu_open = false;
        self.changes_find_open = false;
        self.changes_lang_picker_open = false;
        self.changes_goto_line_open = true;
        self.changes_goto_line_input
            .update(cx, |s, cx| s.set_value("", window, cx));
        self.changes_goto_line_input
            .update(cx, |s, cx| s.focus(window, cx));
        cx.notify();
    }

    pub fn step_changes_find(&mut self, delta: isize, cx: &mut Context<Self>) {
        let query = self
            .changes_find_input
            .read(cx)
            .value()
            .trim()
            .to_lowercase();
        if query.is_empty() {
            return;
        }
        let mode = self.settings.diff_mode;
        let Some((rows, scroll_handle)) = self.active_tab().and_then(|tab| {
            let fd = tab.current_diffs.first()?;
            Some((
                collect_matching_diff_row_indices(fd, mode, &query),
                tab.diff_scroll_handle.clone(),
            ))
        }) else {
            return;
        };
        if rows.is_empty() {
            let msg = self.t("changes.find_no_matches").to_string();
            self.notify_toast(ToastKind::Info, msg, cx);
            return;
        }
        let len = rows.len();
        let next = if delta >= 0 {
            (self.changes_find_match_idx + 1) % len
        } else {
            (self.changes_find_match_idx + len - 1) % len
        };
        self.changes_find_match_idx = next;
        scroll_handle.scroll_to_item(rows[next], gpui_kit::ScrollStrategy::Center);
        cx.notify();
    }

    pub fn count_changes_find_matches(&self, cx: &Context<Self>) -> usize {
        let query = self
            .changes_find_input
            .read(cx)
            .value()
            .trim()
            .to_lowercase();
        if query.is_empty() {
            return 0;
        }
        let mode = self.settings.diff_mode;
        self.active_tab()
            .and_then(|tab| tab.current_diffs.first())
            .map(|fd| collect_matching_diff_row_indices(fd, mode, &query).len())
            .unwrap_or(0)
    }

    pub fn execute_changes_goto_line(&mut self, cx: &mut Context<Self>) {
        let raw = self
            .changes_goto_line_input
            .read(cx)
            .value()
            .trim()
            .to_string();
        let Ok(target_line) = raw.parse::<u32>() else {
            return;
        };
        let mode = self.settings.diff_mode;
        let Some((row_idx, scroll_handle)) = self.active_tab().and_then(|tab| {
            let fd = tab.current_diffs.first()?;
            let idx = find_diff_row_for_line(fd, mode, target_line)?;
            Some((idx, tab.diff_scroll_handle.clone()))
        }) else {
            return;
        };
        scroll_handle.scroll_to_item(row_idx, gpui_kit::ScrollStrategy::Center);
        self.changes_goto_line_open = false;
        cx.notify();
    }

    pub fn remember_changes_defaults(&mut self, cx: &mut Context<Self>) {
        self.persist_settings();
        let msg = self.t("toast.changes_saved_default").to_string();
        self.notify_toast(ToastKind::Success, msg, cx);
    }
}

fn collect_matching_diff_row_indices(
    fd: &FileDiff,
    mode: DiffViewMode,
    query_lower: &str,
) -> Vec<usize> {
    let mut out = Vec::new();
    match mode {
        DiffViewMode::Unified => {
            let mut row = 0usize;
            for h in &fd.hunks {
                row += 1; // hunk header row
                for l in &h.lines {
                    if l.content.to_lowercase().contains(query_lower) {
                        out.push(row);
                    }
                    row += 1;
                }
            }
        }
        DiffViewMode::Split => {
            for (idx, sr) in to_split_rows(fd).iter().enumerate() {
                let left_hit = sr
                    .left
                    .as_ref()
                    .is_some_and(|l| l.content.to_lowercase().contains(query_lower));
                let right_hit = sr
                    .right
                    .as_ref()
                    .is_some_and(|l| l.content.to_lowercase().contains(query_lower));
                if left_hit || right_hit {
                    out.push(idx);
                }
            }
        }
    }
    out
}

fn find_diff_row_for_line(fd: &FileDiff, mode: DiffViewMode, target: u32) -> Option<usize> {
    let mut best: Option<(u32, usize)> = None;
    let consider = |best: &mut Option<(u32, usize)>, lineno: u32, idx: usize| {
        let dist = lineno.abs_diff(target);
        if best.is_none_or(|(b_dist, _)| dist < b_dist) {
            *best = Some((dist, idx));
        }
    };
    match mode {
        DiffViewMode::Unified => {
            let mut row = 0usize;
            for h in &fd.hunks {
                row += 1;
                for l in &h.lines {
                    if let Some(n) = l.new_lineno.or(l.old_lineno) {
                        consider(&mut best, n, row);
                    }
                    row += 1;
                }
            }
        }
        DiffViewMode::Split => {
            for (idx, sr) in to_split_rows(fd).iter().enumerate() {
                if let Some(n) = sr
                    .right
                    .as_ref()
                    .and_then(|l| l.new_lineno)
                    .or_else(|| sr.left.as_ref().and_then(|l| l.old_lineno))
                {
                    consider(&mut best, n, idx);
                }
            }
        }
    }
    best.map(|(_, idx)| idx)
}
