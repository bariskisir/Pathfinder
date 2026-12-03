use crate::state::{ActiveSpecialView, PathFinderApp};
use crate::ui::views::file_compare::file_compare_change_count;
use crate::ui::views::split_diff::{PendingSplitScroll, SplitScrollTarget};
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
        let next_idx = self.active_tab_mut().and_then(|tab| {
            if let ActiveSpecialView::FileCompare {
                diffs,
                current_change_idx,
                ..
            } = &mut tab.special_view
            {
                let total = file_compare_change_count(diffs.first()) as isize;
                if total == 0 {
                    return None;
                }
                let next = (*current_change_idx as isize + delta).rem_euclid(total) as usize;
                *current_change_idx = next;
                Some(next)
            } else {
                None
            }
        });
        if let Some(block_idx) = next_idx {
            self.pending_file_compare_scroll
                .set(Some(PendingSplitScroll {
                    target: SplitScrollTarget::Block(block_idx),
                    strategy: ScrollStrategy::Center,
                }));
        }
        cx.notify();
    }

    pub fn jump_to_file_compare_marker(
        &mut self,
        _row_idx: usize,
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
        self.pending_file_compare_scroll
            .set(Some(PendingSplitScroll {
                target: SplitScrollTarget::Block(change_idx),
                strategy: ScrollStrategy::Center,
            }));
        cx.notify();
    }
}
