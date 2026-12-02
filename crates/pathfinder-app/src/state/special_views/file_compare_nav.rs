use crate::state::{ActiveSpecialView, PathFinderApp};
use crate::ui::views::file_compare::file_compare_change_row_indices;
use gpui_kit::{Context, ScrollStrategy};

impl PathFinderApp {
    pub fn toggle_file_compare_compact(&mut self, cx: &mut Context<Self>) {
        if let Some(tab) = self.active_tab_mut()
            && let ActiveSpecialView::FileCompare { compact, .. } = &mut tab.special_view
        {
            *compact = !*compact;
        }
        self.reload_file_compare_async(cx);
        cx.notify();
    }

    pub fn toggle_file_compare_word_wrap(&mut self, cx: &mut Context<Self>) {
        if let Some(tab) = self.active_tab_mut()
            && let ActiveSpecialView::FileCompare { word_wrap, .. } = &mut tab.special_view
        {
            *word_wrap = !*word_wrap;
        }
        cx.notify();
    }

    pub fn toggle_file_compare_ignore_ws(&mut self, cx: &mut Context<Self>) {
        self.settings.ignore_whitespace = !self.settings.ignore_whitespace;
        self.persist_settings();
        self.reload_file_compare_async(cx);
        self.reload_active_diff_async(cx);
        cx.notify();
    }

    pub fn navigate_file_compare_change(&mut self, delta: isize, cx: &mut Context<Self>) {
        let scroll_target = self.active_tab_mut().and_then(|tab| {
            if let ActiveSpecialView::FileCompare {
                diffs,
                scope,
                current_change_idx,
                word_wrap,
                ..
            } = &mut tab.special_view
            {
                let change_rows = file_compare_change_row_indices(diffs.first(), scope, *word_wrap);
                if change_rows.is_empty() {
                    return None;
                }
                let total = change_rows.len() as isize;
                let next = (*current_change_idx as isize + delta).rem_euclid(total) as usize;
                *current_change_idx = next;
                change_rows.get(next).copied()
            } else {
                None
            }
        });
        if let Some(row_idx) = scroll_target {
            self.file_compare_scroll_handle
                .scroll_to_item(row_idx, ScrollStrategy::Center);
        }
        cx.notify();
    }

    pub fn jump_to_file_compare_marker(
        &mut self,
        row_idx: usize,
        change_idx: usize,
        cx: &mut Context<Self>,
    ) {
        if let Some(tab) = self.active_tab_mut()
            && let ActiveSpecialView::FileCompare {
                current_change_idx, ..
            } = &mut tab.special_view
        {
            *current_change_idx = change_idx;
        }
        self.file_compare_scroll_handle
            .scroll_to_item(row_idx, ScrollStrategy::Center);
        cx.notify();
    }
}
