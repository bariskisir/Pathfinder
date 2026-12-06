use crate::state::{ActiveSpecialView, PathFinderApp, ToastKind};
use crate::ui::views::conflict_solver::conflict_header_row_indices;
use crate::ui::views::overview_ruler::compute_conflict_overview_ruler;
use gpui_kit::{AsyncApp, Context, ScrollStrategy, WeakEntity};
use std::rc::Rc;

impl PathFinderApp {
    pub fn open_conflict_solver(&mut self, path: Option<String>, cx: &mut Context<Self>) {
        self.open_menu = None;
        self.context_menu = None;
        self.detail_windows.focus_special_view = true;
        let target = path.or_else(|| {
            self.active_tab().and_then(|t| {
                t.selected_files
                    .first()
                    .filter(|p| {
                        t.status
                            .entries
                            .iter()
                            .any(|e| &e.path == *p && e.is_conflict)
                    })
                    .cloned()
                    .or_else(|| t.status.conflict_paths().into_iter().next())
            })
        });
        let Some(rel_path) = target else {
            let msg = self.t("toast.no_conflicts").to_string();
            self.notify_toast(ToastKind::Info, msg, cx);
            return;
        };
        let Some(repo) = self.active_tab().map(|t| t.repo.clone()) else {
            return;
        };
        let root = repo.root().to_path_buf();
        let busy = self.tf("busy.loading_conflict_solver", &[("path", &rel_path)]);
        self.begin_job(busy, cx);

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let doc_res = cx
                    .background_executor()
                    .spawn(async move {
                        repo.load_conflict_document(&rel_path).map(|doc| {
                            let ruler = compute_conflict_overview_ruler(&doc);
                            (doc, ruler)
                        })
                    })
                    .await;

                let _ = this.update(cx, |app, cx| {
                    app.end_job(cx);
                    match doc_res {
                        Ok((doc, ruler)) => {
                            let first_row =
                                conflict_header_row_indices(&doc, app.settings.diff_word_wrap)
                                    .first()
                                    .copied()
                                    .unwrap_or(0);
                            app.conflict_current_idx = 0;
                            app.conflict_manual_edit = false;
                            app.conflict_editor_synced = false;
                            app.conflict_overview_ruler = Rc::new(ruler);
                            if let Some(tab) = app.tabs.iter_mut().find(|t| t.repo.root() == root) {
                                tab.special_view = ActiveSpecialView::ConflictSolver(doc);
                            }
                            app.conflict_solver_scroll_handle
                                .scroll_to_item(first_row, ScrollStrategy::Center);
                            cx.notify();
                        }
                        Err(e) => app.notify_toast(ToastKind::Error, e.to_string(), cx),
                    }
                });
            },
        )
        .detach();
    }

    pub fn jump_to_conflict_marker(
        &mut self,
        row_idx: usize,
        conflict_idx: usize,
        cx: &mut Context<Self>,
    ) {
        self.conflict_current_idx = conflict_idx;
        self.conflict_solver_scroll_handle
            .scroll_to_item(row_idx, ScrollStrategy::Center);
        cx.notify();
    }

    pub fn navigate_conflict(&mut self, delta: isize, cx: &mut Context<Self>) {
        let word_wrap = self.settings.diff_word_wrap;
        let rows = self.active_tab().and_then(|tab| {
            if let ActiveSpecialView::ConflictSolver(doc) = &tab.special_view {
                Some(conflict_header_row_indices(doc, word_wrap))
            } else {
                None
            }
        });
        if let Some(conflict_rows) = rows
            && !conflict_rows.is_empty()
        {
            let total = conflict_rows.len() as isize;
            let next = (self.conflict_current_idx as isize + delta).rem_euclid(total) as usize;
            self.conflict_current_idx = next;
            if let Some(&row_idx) = conflict_rows.get(next) {
                self.conflict_solver_scroll_handle
                    .scroll_to_item(row_idx, ScrollStrategy::Center);
            }
        }
        cx.notify();
    }
}
