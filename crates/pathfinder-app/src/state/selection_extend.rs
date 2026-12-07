use crate::state::{ActiveModal, ActiveSpecialView, FileSortColumn, FocusedPane, PathFinderApp};
use gpui_kit::{Context, ScrollStrategy, Window};
use pathfinder_core::DiffViewMode;
use pathfinder_git::DiffScope;

impl PathFinderApp {
    /// Extends or contracts the Working Tree file selection by `delta` rows (`Shift+Up`/`Shift+Down`).
    pub fn extend_file_selection(&mut self, delta: isize, cx: &mut Context<Self>) {
        if self.modal != ActiveModal::None
            || self.open_menu.is_some()
            || self.context_menu.is_some()
        {
            return;
        }
        if self
            .active_tab()
            .is_some_and(|t| !matches!(t.special_view, ActiveSpecialView::None))
        {
            return;
        }
        if matches!(
            self.focused_pane,
            FocusedPane::Journal | FocusedPane::LogGraph | FocusedPane::WorkflowGraph
        ) {
            self.extend_commit_selection(self.focused_pane, delta, cx);
            return;
        }
        if self.focused_pane != FocusedPane::Files {
            return;
        }
        let search = self.file_filter_input.read(cx).value().to_string();
        let filters = self.settings.file_filters.clone();
        let prev_anchor = self.file_selection_anchor.clone();
        let prev_cursor = self.file_selection_cursor.clone();
        let updated = {
            let Some(tab) = self.active_tab_mut() else {
                return;
            };
            let root = tab.repo.root().to_path_buf();
            let (files, _) = tab.get_filtered_files(&filters, &search);
            if files.is_empty() {
                return;
            }
            let cur_idx = prev_cursor
                .as_ref()
                .filter(|(r, _)| r == &root)
                .and_then(|(_, p)| files.iter().position(|f| &f.path == p))
                .or_else(|| {
                    tab.selected_files
                        .last()
                        .and_then(|sel| files.iter().position(|f| &f.path == sel))
                });
            let (anchor_idx, next_idx) = match cur_idx {
                Some(cur) => {
                    let anchor = prev_anchor
                        .as_ref()
                        .filter(|(r, _)| r == &root)
                        .and_then(|(_, p)| files.iter().position(|f| &f.path == p))
                        .unwrap_or(cur);
                    let next =
                        (cur as i64 + delta as i64).clamp(0, (files.len() - 1) as i64) as usize;
                    (anchor, next)
                }
                None => {
                    let start = if delta < 0 { files.len() - 1 } else { 0 };
                    (start, start)
                }
            };
            let lo = anchor_idx.min(next_idx);
            let hi = anchor_idx.max(next_idx);
            tab.selected_files = files[lo..=hi].iter().map(|f| f.path.clone()).collect();
            tab.diff_scope = DiffScope::WorkingTreeVsIndex;
            tab.files_scroll_handle
                .scroll_to_item(next_idx, ScrollStrategy::Nearest);
            (
                root,
                files[anchor_idx].path.clone(),
                files[next_idx].path.clone(),
            )
        };
        self.file_selection_anchor = Some((updated.0.clone(), updated.1));
        self.file_selection_cursor = Some((updated.0, updated.2));
        self.reload_active_diff_async(cx);
        cx.notify();
    }

    /// Returns `true` if any text input that lives inside a modal currently holds focus.
    pub fn is_modal_input_focused(&self, window: &Window, cx: &Context<Self>) -> bool {
        use gpui_kit::Focusable as _;
        let in_modal_inputs = self
            .modal_input_1
            .read(cx)
            .focus_handle(cx)
            .is_focused(window)
            || self
                .modal_input_2
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
            || self
                .modal_input_3
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
            || self
                .pref_git_name_input
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
            || self
                .pref_git_email_input
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
            || self
                .pref_git_path_input
                .read(cx)
                .focus_handle(cx)
                .is_focused(window);
        if in_modal_inputs {
            return true;
        }
        matches!(self.modal, ActiveModal::CommitDialog)
            && self
                .commit_message_input
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
    }

    pub fn toggle_file_sort(&mut self, col: FileSortColumn, cx: &mut Context<Self>) {
        if let Some(tab) = self.active_tab_mut() {
            if tab.file_sort == col {
                tab.file_sort_asc = !tab.file_sort_asc;
            } else {
                tab.file_sort = col;
                tab.file_sort_asc = true;
            }
        }
        cx.notify();
    }

    pub fn set_diff_scope(&mut self, scope: DiffScope, cx: &mut Context<Self>) {
        if let Some(tab) = self.active_tab_mut() {
            tab.diff_scope = scope;
        }
        self.reload_active_diff_async(cx);
        cx.notify();
    }

    pub fn toggle_diff_view_mode(&mut self, mode: DiffViewMode, cx: &mut Context<Self>) {
        self.settings.diff_mode = mode;
        self.persist_settings();
        cx.notify();
    }

    pub fn toggle_diff_compact(&mut self, cx: &mut Context<Self>) {
        self.settings.diff_compact = !self.settings.diff_compact;
        self.persist_settings();
        self.reload_active_diff_async(cx);
        self.reload_selected_commit_file_if_open(cx);
        cx.notify();
    }

    pub fn toggle_diff_word_wrap(&mut self, cx: &mut Context<Self>) {
        self.settings.diff_word_wrap = !self.settings.diff_word_wrap;
        self.persist_settings();
        cx.notify();
    }

    /// Marks `pane` as the active keyboard-navigable pane and focuses the workspace root
    /// so Up/Down/PageUp/PageDown/Home/End/Enter immediately drive selection.
    pub fn focus_pane(&mut self, pane: FocusedPane, window: &mut Window, cx: &mut Context<Self>) {
        self.focused_pane = pane;
        window.focus(&self.focus_handle, cx);
    }
}
