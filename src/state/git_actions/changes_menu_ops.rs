use crate::foundation::DiffViewMode;
use crate::git::{DiffScope, FileDiff, to_split_rows};
use crate::state::{FocusedPane, PathFinderApp, ToastKind};
use crate::ui::views::split_diff::{PendingSplitScroll, SplitScrollTarget};
use gpui_kit::{Context, Window};
use std::rc::{Rc, Weak};

pub(in crate::state) struct ChangesSearch {
    source: Weak<Vec<FileDiff>>,
    mode: DiffViewMode,
    query: String,
    matches: Vec<DiffTarget>,
    current: Option<usize>,
}

#[derive(Clone, Copy)]
enum DiffTarget {
    Unified(usize),
    Split(SplitScrollTarget),
}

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
        let automatic = self.settings.diff_scope_automatic;
        if let Some(tab) = self.active_tab_mut() {
            tab.diff_scope_explicit = !automatic;
            if automatic {
                tab.diff_scope = DiffScope::WorkingTreeVsIndex;
            }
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
        self.changes_search = None;
        self.changes_find_input.update(cx, |s, cx| s.focus(window, cx));
        cx.notify();
    }

    pub fn open_changes_goto_line(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.changes_menu_open = false;
        self.changes_find_open = false;
        self.changes_lang_picker_open = false;
        self.changes_goto_line_open = true;
        self.changes_goto_line_input.update(cx, |s, cx| s.set_value("", window, cx));
        self.changes_goto_line_input.update(cx, |s, cx| s.focus(window, cx));
        cx.notify();
    }

    pub fn close_changes_input(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.changes_find_open = false;
        self.changes_goto_line_open = false;
        self.focus_pane(FocusedPane::Changes, window, cx);
        cx.notify();
    }

    fn changes_matches(&mut self, cx: &Context<Self>) -> Option<&mut ChangesSearch> {
        let value = self.changes_find_input.read(cx).value();
        let query = value.trim();
        let mode = self.settings.diff_mode;
        let tab = self.active_tab()?;
        if query.is_empty() || tab.diff_loading {
            self.changes_search = None;
            return None;
        }
        let source = Rc::downgrade(&tab.current_diffs);
        if self
            .changes_search
            .as_ref()
            .is_none_or(|s| s.mode != mode || s.query != query || !s.source.ptr_eq(&source))
        {
            let mut matches = Vec::new();
            if let Some(fd) = tab.current_diffs.first() {
                let lower = query.to_lowercase();
                visit_diff_rows(fd, mode, |target, _, left, right| {
                    if left.to_lowercase().contains(&lower)
                        || right.is_some_and(|s| s.to_lowercase().contains(&lower))
                    {
                        matches.push(target);
                    }
                });
            }
            self.changes_search =
                Some(ChangesSearch { source, mode, query: query.to_string(), matches, current: None });
        }
        self.changes_search.as_mut()
    }

    pub fn changes_find_position(&mut self, cx: &Context<Self>) -> Option<(usize, usize)> {
        self.changes_matches(cx).map(|s| (s.current.map_or(0, |i| i + 1), s.matches.len()))
    }

    pub fn step_changes_find(&mut self, delta: isize, cx: &mut Context<Self>) {
        let Some(search) = self.changes_matches(cx) else {
            return;
        };
        let len = search.matches.len();
        if len == 0 {
            if !self.changes_find_open {
                self.notify_toast(ToastKind::Info, self.t("changes.find_no_matches").to_string(), cx);
            }
            return;
        }
        let next = match (search.current, delta >= 0) {
            (None, true) => 0,
            (None, false) => len - 1,
            (Some(i), true) => (i + 1) % len,
            (Some(i), false) => (i + len - 1) % len,
        };
        search.current = Some(next);
        let target = search.matches[next];
        self.scroll_changes_to(target);
        cx.notify();
    }

    pub fn changes_goto_target(&self, cx: &Context<Self>) -> Option<u32> {
        let line = self.changes_goto_line_input.read(cx).value().trim().parse::<u32>().ok()?;
        let tab = self.active_tab()?;
        (line > 0 && !tab.diff_loading && tab.current_diffs.first().is_some_and(|fd| !fd.hunks.is_empty()))
            .then_some(line)
    }

    pub fn execute_changes_goto_line(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(line) = self.changes_goto_target(cx) else {
            return;
        };
        let Some(fd) = self.active_tab().and_then(|tab| tab.current_diffs.first()) else {
            return;
        };
        let mut best = None;
        visit_diff_rows(fd, self.settings.diff_mode, |target, number, _, _| {
            let distance = number.abs_diff(line);
            if best.is_none_or(|(d, _)| distance < d) {
                best = Some((distance, target));
            }
        });
        if let Some((_, target)) = best {
            self.scroll_changes_to(target);
            self.close_changes_input(window, cx);
        }
    }

    fn scroll_changes_to(&self, target: DiffTarget) {
        let Some(tab) = self.active_tab() else {
            return;
        };
        let strategy = gpui_kit::ScrollStrategy::Center;
        match target {
            DiffTarget::Split(target) => {
                tab.pending_diff_scroll.set(Some(PendingSplitScroll { target, strategy }))
            }
            DiffTarget::Unified(row) => tab.diff_scroll_handle.scroll_to_item(row, strategy),
        }
    }

    pub fn remember_changes_defaults(&mut self, cx: &mut Context<Self>) {
        self.persist_settings();
        let msg = self.t("toast.changes_saved_default").to_string();
        self.notify_toast(ToastKind::Success, msg, cx);
    }
}

fn visit_diff_rows(fd: &FileDiff, mode: DiffViewMode, mut visit: impl FnMut(DiffTarget, u32, &str, Option<&str>)) {
    match mode {
        DiffViewMode::Unified => {
            let mut row = 0;
            for (idx, hunk) in fd.hunks.iter().enumerate() {
                row += usize::from(fd.hidden_lines_before_hunk(idx) > 0);
                for line in &hunk.lines {
                    if let Some(number) = line.new_lineno.or(line.old_lineno) {
                        visit(DiffTarget::Unified(row), number, &line.content, None);
                    }
                    row += 1;
                }
            }
        }
        DiffViewMode::Split => {
            for row in to_split_rows(fd) {
                let right = row.right.and_then(|line| line.new_lineno);
                let left = row.left.and_then(|line| line.old_lineno);
                if let Some(number) = right.or(left) {
                    let target = SplitScrollTarget::Line(row.hunk_index, number, right.is_some());
                    let text = row.left.or(row.right).map_or("", |line| line.content.as_str());
                    let other = row
                        .left
                        .zip(row.right)
                        .and_then(|(l, r)| (!std::ptr::eq(l, r)).then_some(r.content.as_str()));
                    visit(DiffTarget::Split(target), number, text, other);
                }
            }
        }
    }
}
