use super::resolve_next_index;
use crate::state::{ActiveModal, DIFF_LINE_HEIGHT, PathFinderApp, SplitFocusArea};
use gpui_kit::{Context, ScrollHandle, point, px};

/// Scrolls any GPUI `ScrollHandle` (including `VirtualListScrollHandle::base_handle()`)
/// smoothly by `delta` (`±1` for Up/Down arrows, `±15` for PageUp/PageDown,
/// `isize::MIN/4` for Home, `isize::MAX/4` for End).
pub(crate) fn scroll_handle_by_delta(handle: &ScrollHandle, delta: isize, line_step: f32) {
    let cur = handle.offset();
    let max_y = f32::from(handle.max_offset().y).max(0.0);
    let new_y = if delta == isize::MIN / 4 {
        0.0
    } else if delta == isize::MAX / 4 {
        -max_y
    } else {
        let step = if delta.abs() == 1 {
            (delta as f32) * line_step * 2.0
        } else {
            (delta as f32) * line_step
        };
        (f32::from(cur.y) - step).clamp(-max_y, 0.0)
    };
    handle.set_offset(point(cur.x, px(new_y)));
}

pub(crate) fn key_to_nav_delta(key: &str) -> Option<isize> {
    match key {
        "up" => Some(-1),
        "down" => Some(1),
        "pageup" => Some(-15),
        "pagedown" => Some(15),
        "home" => Some(isize::MIN / 4),
        "end" => Some(isize::MAX / 4),
        _ => None,
    }
}

impl PathFinderApp {
    /// Handles keyboard navigation inside the full-window Commit Inspector modal:
    /// - `Tab` switches focus between the Changed Files list (`List`) and Diff code (`Code`).
    /// - `Enter` opens File Compare for the selected file when `List` is focused.
    /// - `Up`/`Down`/`PageUp`/`PageDown`/`Home`/`End` navigate files or scroll diff code
    ///   according to `commit_inspector_focus`.
    pub fn handle_commit_inspector_key(&mut self, key: &str, cx: &mut Context<Self>) -> bool {
        let is_inspector = matches!(
            self.modal,
            ActiveModal::CommitInspector { .. } | ActiveModal::StashInspector { .. }
        );
        if !is_inspector {
            return false;
        }
        if key == "tab" {
            self.commit_inspector_focus = match self.commit_inspector_focus {
                SplitFocusArea::List => SplitFocusArea::Code,
                SplitFocusArea::Code => SplitFocusArea::List,
            };
            cx.notify();
            return true;
        }
        if matches!(key, "enter" | "return") {
            if self.commit_inspector_focus == SplitFocusArea::List
                && let ActiveModal::CommitInspector {
                    hash,
                    selected_file_idx,
                } = self.modal.clone()
                && let Some(path) = self
                    .active_tab()
                    .and_then(|t| t.selected_commit_files.get(selected_file_idx))
                    .map(|f| f.path.clone())
            {
                self.open_commit_file_compare(hash, path, selected_file_idx, cx);
                return true;
            }
            return false;
        }
        let Some(delta) = key_to_nav_delta(key) else {
            return false;
        };
        if self.commit_inspector_focus == SplitFocusArea::Code {
            self.scroll_commit_diff(delta, cx);
            return true;
        }
        match self.modal.clone() {
            ActiveModal::CommitInspector {
                hash,
                selected_file_idx,
            } => {
                let len = self
                    .active_tab()
                    .map(|t| t.selected_commit_files.len())
                    .unwrap_or(0);
                if len == 0 {
                    return true;
                }
                let next_idx = resolve_next_index(Some(selected_file_idx.min(len - 1)), len, delta);
                self.modal = ActiveModal::CommitInspector {
                    hash,
                    selected_file_idx: next_idx,
                };
                self.commit_inspector_files_scroll.scroll_to_item(next_idx);
                if let Some(tab) = self.active_tab() {
                    tab.commit_diff_scroll_handle
                        .base_handle()
                        .set_offset(point(px(0.0), px(0.0)));
                }
                self.select_commit_file_async(next_idx, cx);
                true
            }
            ActiveModal::StashInspector {
                selector,
                message,
                selected_file_idx,
            } => {
                let len = self
                    .active_tab()
                    .map(|t| t.selected_stash_diffs.len())
                    .unwrap_or(0);
                if len == 0 {
                    return true;
                }
                let next_idx = resolve_next_index(Some(selected_file_idx.min(len - 1)), len, delta);
                self.modal = ActiveModal::StashInspector {
                    selector,
                    message,
                    selected_file_idx: next_idx,
                };
                self.commit_inspector_files_scroll.scroll_to_item(next_idx);
                if let Some(tab) = self.active_tab() {
                    tab.commit_diff_scroll_handle
                        .base_handle()
                        .set_offset(point(px(0.0), px(0.0)));
                }
                cx.notify();
                true
            }
            _ => false,
        }
    }

    pub(super) fn move_selection_commit_files(&mut self, delta: isize, cx: &mut Context<Self>) {
        let Some((len, cur)) = self
            .active_tab()
            .map(|t| (t.selected_commit_files.len(), t.selected_commit_file_idx))
        else {
            return;
        };
        if len == 0 {
            return;
        }
        let next_idx = resolve_next_index(Some(cur.min(len - 1)), len, delta);
        self.log_commit_files_scroll.scroll_to_item(next_idx);
        self.wf_commit_files_scroll.scroll_to_item(next_idx);
        if let Some(tab) = self.active_tab() {
            tab.commit_diff_scroll_handle
                .base_handle()
                .set_offset(point(px(0.0), px(0.0)));
        }
        self.select_commit_file_async(next_idx, cx);
    }

    pub(super) fn scroll_active_diff(&mut self, delta: isize, cx: &mut Context<Self>) {
        if let Some(tab) = self.active_tab() {
            scroll_handle_by_delta(
                tab.diff_scroll_handle.base_handle(),
                delta,
                DIFF_LINE_HEIGHT,
            );
            cx.notify();
        }
    }

    pub(super) fn scroll_commit_diff(&mut self, delta: isize, cx: &mut Context<Self>) {
        if let Some(tab) = self.active_tab() {
            scroll_handle_by_delta(
                tab.commit_diff_scroll_handle.base_handle(),
                delta,
                DIFF_LINE_HEIGHT,
            );
            cx.notify();
        }
    }
}
