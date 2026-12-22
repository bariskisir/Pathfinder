mod edit;

use crate::state::special_views::file_compare::inline::split_lines_keep_meta;
use crate::state::{ActiveSpecialView, PathFinderApp, ToastKind};
use crate::ui::views::index_editor::{
    build_index_editor_doc, compute_index_editor_ruler, splice_index_lines,
};
use gpui_kit::{AppContext, AsyncApp, Context, ScrollStrategy, WeakEntity, Window};
use std::rc::Rc;

impl PathFinderApp {
    pub fn open_index_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_menu = None;
        self.context_menu = None;
        self.detail_windows.focus_special_view = true;
        self.index_editor_editing_line = None;
        self.index_editor_scroll_x = 0.0;
        self.hovered_gutter_block = None;

        let Some(rel_path) = self
            .active_tab()
            .and_then(|t| t.selected_files.first().cloned())
        else {
            let msg = self.t("toast.select_file_index_editor").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        };
        let Some(repo) = self.active_tab().map(|t| t.repo.clone()) else {
            return;
        };
        let root = repo.root().to_path_buf();
        let wh = window.window_handle();
        let rp = rel_path.clone();
        let busy = self.tf("busy.opening_index_editor", &[("path", &rel_path)]);
        self.begin_job(busy, cx);

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let contents = cx
                    .background_executor()
                    .spawn(async move { repo.read_index_editor_contents(&rp) })
                    .await;

                let _ = cx.update_window(wh, |_, window, cx| {
                    let _ = this.update(cx, |app, cx| {
                        app.end_job(cx);
                        match contents {
                            Ok((head, index, worktree)) => {
                                let editor_text = index
                                    .clone()
                                    .or_else(|| worktree.clone())
                                    .unwrap_or_default();
                                let doc = build_index_editor_doc(
                                    &rel_path,
                                    head.as_deref().unwrap_or(""),
                                    &editor_text,
                                    worktree.as_deref().unwrap_or(""),
                                    app.settings.word_level_diff,
                                    app.settings.max_diff_lines,
                                );
                                let ruler = compute_index_editor_ruler(&doc);
                                let first_row = doc.changes.first().map(|c| c.first_row);

                                app.syncing_ie_editor = true;
                                app.code_editor_input.update(cx, |s, cx| {
                                    s.set_highlighter(rel_path.clone(), cx);
                                    s.set_value(editor_text, window, cx);
                                });
                                app.syncing_ie_editor = false;

                                if let Some(tab) =
                                    app.tabs.iter_mut().find(|t| t.repo.root() == root)
                                {
                                    tab.special_view = ActiveSpecialView::IndexEditor {
                                        path: rel_path,
                                        head,
                                        index,
                                        worktree,
                                        doc: Rc::new(doc),
                                        current_change_idx: 0,
                                        overview_ruler: Rc::new(ruler),
                                    };
                                }
                                app.pending_index_editor_scroll = first_row;
                                if let Some(r) = first_row {
                                    app.index_editor_scroll_handle
                                        .scroll_to_item(r, ScrollStrategy::Center);
                                } else {
                                    app.index_editor_scroll_handle
                                        .scroll_to_item(0, ScrollStrategy::Top);
                                }
                                cx.notify();
                            }
                            Err(e) => app.notify_toast(ToastKind::Error, e.to_string(), cx),
                        }
                    });
                });
            },
        )
        .detach();
    }

    pub(crate) fn recompute_index_editor_live_doc(
        &mut self,
        live_index: &str,
        cx: &mut Context<Self>,
    ) {
        let word_level = self.settings.word_level_diff;
        let max_lines = self.settings.max_diff_lines;
        if let Some(tab) = self.active_tab_mut()
            && let ActiveSpecialView::IndexEditor {
                path,
                head,
                worktree,
                doc,
                current_change_idx,
                overview_ruler,
                ..
            } = &mut tab.special_view
        {
            let next_doc = build_index_editor_doc(
                path,
                head.as_deref().unwrap_or(""),
                live_index,
                worktree.as_deref().unwrap_or(""),
                word_level,
                max_lines,
            );
            let next_ruler = compute_index_editor_ruler(&next_doc);
            if next_doc.changes.is_empty() {
                *current_change_idx = 0;
            } else {
                *current_change_idx = (*current_change_idx).min(next_doc.changes.len() - 1);
            }
            *doc = Rc::new(next_doc);
            *overview_ruler = Rc::new(next_ruler);
        }
        cx.notify();
    }

    pub fn navigate_index_editor_change(&mut self, delta: isize, cx: &mut Context<Self>) {
        let target_row = self.active_tab_mut().and_then(|tab| {
            let ActiveSpecialView::IndexEditor {
                doc,
                current_change_idx,
                ..
            } = &mut tab.special_view
            else {
                return None;
            };
            let total = doc.changes.len();
            if total == 0 {
                return None;
            }
            let next = if delta >= 0 {
                (*current_change_idx + 1).min(total - 1)
            } else {
                current_change_idx.saturating_sub(1)
            };
            *current_change_idx = next;
            Some(doc.changes[next].first_row)
        });
        if let Some(row) = target_row {
            self.index_editor_scroll_handle
                .scroll_to_item(row, ScrollStrategy::Center);
            cx.notify();
        }
    }

    pub(crate) fn jump_to_index_editor_marker(
        &mut self,
        target_row: usize,
        change_idx: usize,
        cx: &mut Context<Self>,
    ) {
        if let Some(tab) = self.active_tab_mut()
            && let ActiveSpecialView::IndexEditor {
                doc,
                current_change_idx,
                ..
            } = &mut tab.special_view
            && !doc.changes.is_empty()
        {
            *current_change_idx = change_idx.min(doc.changes.len() - 1);
        }
        self.index_editor_scroll_handle
            .scroll_to_item(target_row, ScrollStrategy::Center);
        cx.notify();
    }

    pub(crate) fn index_editor_set_full_text(
        &mut self,
        text: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.hovered_gutter_block = None;
        self.index_editor_editing_line = None;
        self.syncing_ie_editor = true;
        self.code_editor_input
            .update(cx, |s, cx| s.set_value(text.clone(), window, cx));
        self.syncing_ie_editor = false;
        self.recompute_index_editor_live_doc(&text, cx);
    }

    pub(crate) fn index_editor_apply_left_block(
        &mut self,
        block_id: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(block) = self.active_tab().and_then(|t| {
            let ActiveSpecialView::IndexEditor { doc, .. } = &t.special_view else {
                return None;
            };
            doc.left_blocks.get(block_id).cloned()
        }) else {
            return;
        };
        self.apply_index_editor_splice(
            block.index_start,
            block.index_end,
            &block.replacement_lines,
            window,
            cx,
        );
    }

    pub(crate) fn index_editor_apply_right_block(
        &mut self,
        block_id: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(block) = self.active_tab().and_then(|t| {
            let ActiveSpecialView::IndexEditor { doc, .. } = &t.special_view else {
                return None;
            };
            doc.right_blocks.get(block_id).cloned()
        }) else {
            return;
        };
        self.apply_index_editor_splice(
            block.index_start,
            block.index_end,
            &block.replacement_lines,
            window,
            cx,
        );
    }

    pub(crate) fn index_editor_take_active_left(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let left_id = self.active_tab().and_then(|t| {
            let ActiveSpecialView::IndexEditor {
                doc,
                current_change_idx,
                ..
            } = &t.special_view
            else {
                return None;
            };
            doc.changes
                .get(*current_change_idx)
                .and_then(|c| c.left_block)
        });
        if let Some(bid) = left_id {
            self.index_editor_apply_left_block(bid, window, cx);
        }
    }

    pub(crate) fn index_editor_take_active_right(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let right_id = self.active_tab().and_then(|t| {
            let ActiveSpecialView::IndexEditor {
                doc,
                current_change_idx,
                ..
            } = &t.special_view
            else {
                return None;
            };
            doc.changes
                .get(*current_change_idx)
                .and_then(|c| c.right_block)
        });
        if let Some(bid) = right_id {
            self.index_editor_apply_right_block(bid, window, cx);
        }
    }

    fn apply_index_editor_splice(
        &mut self,
        start: usize,
        end: usize,
        replacement: &[String],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.hovered_gutter_block = None;
        let current = self.code_editor_input.read(cx).value().to_string();
        let next = splice_index_lines(&current, start, end, replacement);
        self.syncing_ie_editor = true;
        self.code_editor_input
            .update(cx, |s, cx| s.set_value(next.clone(), window, cx));
        self.syncing_ie_editor = false;

        if let Some(edit_idx) = self.index_editor_editing_line {
            let (lines, _, _) = split_lines_keep_meta(&next);
            if edit_idx >= lines.len() {
                self.index_editor_editing_line = None;
            } else {
                let line_txt = lines[edit_idx].clone();
                self.syncing_ie_editor = true;
                self.index_editor_line_input
                    .update(cx, |s, cx| s.set_value(line_txt, window, cx));
                self.syncing_ie_editor = false;
            }
        }
        self.recompute_index_editor_live_doc(&next, cx);
    }

    pub fn save_index_editor(&mut self, cx: &mut Context<Self>) {
        let content = self.code_editor_input.read(cx).value().to_string();
        let Some(path) = self.active_tab().and_then(|t| {
            if let ActiveSpecialView::IndexEditor { path, .. } = &t.special_view {
                Some(path.clone())
            } else {
                None
            }
        }) else {
            return;
        };

        let busy = self.t("busy.writing_index").to_string();
        let ok = self.t("toast.index_updated").to_string();
        self.run_async_git_op_with_callback(
            busy,
            ok,
            move |repo| repo.write_index_content(&path, content.as_bytes()),
            Some(Box::new(|app, _| {
                app.index_editor_editing_line = None;
                app.hovered_gutter_block = None;
                if let Some(tab) = app.active_tab_mut() {
                    tab.special_view = ActiveSpecialView::None;
                }
            })),
            cx,
        );
    }
}
