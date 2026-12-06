use crate::state::{ActiveModal, PathFinderApp};
use crate::ui::views::file_compare::file_compare_change_count;
use crate::ui::views::split_diff::{PendingSplitScroll, SplitScrollTarget};
use gpui_kit::{Context, ScrollStrategy};
use pathfinder_core::{DiffViewMode, Perspective};
use pathfinder_git::{DiffLineKind, FileDiff};

fn unified_row_for_change_block(fd: &FileDiff, target_block: usize) -> usize {
    let mut row = 0usize;
    let mut block_idx = 0usize;
    for hunk in &fd.hunks {
        row += 1;
        let mut in_block = false;
        for line in &hunk.lines {
            let changed = line.kind != DiffLineKind::Context;
            if changed && !in_block {
                if block_idx == target_block {
                    return row;
                }
                block_idx += 1;
                in_block = true;
            } else if !changed {
                in_block = false;
            }
            row += 1;
        }
    }
    0
}

impl PathFinderApp {
    /// Sets exact unified diff context lines (`1`, `3`, `5`, `10`), enables Compact mode,
    /// and refreshes both the Changes pane and any open Commit Details diff.
    pub fn set_diff_context_lines(&mut self, lines: u32, cx: &mut Context<Self>) {
        self.settings.diff_context_lines = lines.clamp(1, 20);
        self.settings.diff_compact = true;
        self.persist_settings();
        self.reload_active_diff_async(cx);
        self.reload_selected_commit_file_if_open(cx);
        cx.notify();
    }

    /// Reloads the selected commit's active file diff when Commit Details or Log/Workflow is open.
    pub fn reload_selected_commit_file_if_open(&mut self, cx: &mut Context<Self>) {
        let should_reload = matches!(self.modal, ActiveModal::CommitInspector { .. })
            || matches!(
                self.perspective,
                Perspective::LogGraph | Perspective::Workflow
            );
        if !should_reload {
            return;
        }
        let file_idx = match self.modal {
            ActiveModal::CommitInspector {
                selected_file_idx, ..
            } => Some(selected_file_idx),
            _ => self
                .active_tab()
                .filter(|t| t.selected_commit_hash.is_some())
                .map(|t| t.selected_commit_file_idx),
        };
        if let Some(idx) = file_idx {
            self.select_commit_file_async(idx, cx);
        }
    }

    /// Steps to the previous (`-1`) or next (`+1`) change block inside Commit Details.
    pub fn navigate_commit_diff_change(&mut self, delta: isize, cx: &mut Context<Self>) {
        let mode = self.settings.diff_mode;
        let Some((total, fd, handle, pending)) = self.active_tab().and_then(|tab| {
            let fd = tab.selected_commit_diffs.first()?;
            let total = file_compare_change_count(Some(fd));
            (total > 0).then(|| {
                (
                    total,
                    fd.clone(),
                    tab.commit_diff_scroll_handle.clone(),
                    tab.pending_commit_diff_scroll.clone(),
                )
            })
        }) else {
            return;
        };
        let cur = self.commit_inspector_change_idx.min(total - 1);
        let next = if delta >= 0 {
            (cur + 1) % total
        } else if cur == 0 {
            total - 1
        } else {
            cur - 1
        };
        self.commit_inspector_change_idx = next;
        if mode == DiffViewMode::Split {
            pending.set(Some(PendingSplitScroll {
                target: SplitScrollTarget::Block(next),
                strategy: ScrollStrategy::Center,
            }));
        } else {
            let row = unified_row_for_change_block(&fd, next);
            handle.scroll_to_item(row, ScrollStrategy::Center);
        }
        cx.notify();
    }

    /// Jumps directly to a change block clicked on the Commit Details Overview Ruler.
    pub fn jump_to_commit_diff_change(
        &mut self,
        target_row: usize,
        change_idx: usize,
        cx: &mut Context<Self>,
    ) {
        let mode = self.settings.diff_mode;
        self.commit_inspector_change_idx = change_idx;
        if let Some(tab) = self.active_tab() {
            if mode == DiffViewMode::Split {
                tab.pending_commit_diff_scroll.set(Some(PendingSplitScroll {
                    target: SplitScrollTarget::Block(change_idx),
                    strategy: ScrollStrategy::Center,
                }));
            } else {
                tab.commit_diff_scroll_handle
                    .scroll_to_item(target_row, ScrollStrategy::Center);
            }
        }
        cx.notify();
    }
}
