use crate::state::{ActiveSpecialView, PathFinderApp};
use crate::ui::views::overview_ruler::compute_conflict_overview_ruler;
use gpui_kit::Context;
use pathfinder_git::ConflictResolution;
use std::rc::Rc;

impl PathFinderApp {
    pub fn resolve_conflict_block(
        &mut self,
        block_id: usize,
        resolution: ConflictResolution,
        cx: &mut Context<Self>,
    ) {
        let updated_ruler = self.active_tab_mut().and_then(|tab| {
            if let ActiveSpecialView::ConflictSolver(doc) = &mut tab.special_view {
                doc.resolve_block(block_id, resolution);
                Some(compute_conflict_overview_ruler(doc))
            } else {
                None
            }
        });
        if let Some(ruler) = updated_ruler {
            self.conflict_overview_ruler = Rc::new(ruler);
        }
        cx.notify();
    }

    pub fn resolve_all_conflicts(
        &mut self,
        resolution: ConflictResolution,
        cx: &mut Context<Self>,
    ) {
        let updated_ruler = self.active_tab_mut().and_then(|tab| {
            if let ActiveSpecialView::ConflictSolver(doc) = &mut tab.special_view {
                doc.resolve_all(resolution);
                Some(compute_conflict_overview_ruler(doc))
            } else {
                None
            }
        });
        if let Some(ruler) = updated_ruler {
            self.conflict_overview_ruler = Rc::new(ruler);
        }
        cx.notify();
    }

    pub fn save_conflict_solver(&mut self, mark_resolved: bool, cx: &mut Context<Self>) {
        let Some((path, merged)) = self.active_tab().and_then(|t| {
            if let ActiveSpecialView::ConflictSolver(doc) = &t.special_view {
                Some((doc.path.clone(), doc.render_merged_result()))
            } else {
                None
            }
        }) else {
            return;
        };

        let busy = self.t("busy.saving_conflict").to_string();
        let ok = self.t("toast.conflict_saved").to_string();
        self.run_async_git_op_with_callback(
            busy,
            ok,
            move |repo| repo.save_conflict_resolution(&path, &merged, mark_resolved),
            Some(Box::new(|app, _| {
                if let Some(tab) = app.active_tab_mut() {
                    tab.special_view = ActiveSpecialView::None;
                }
            })),
            cx,
        );
    }

    pub fn resolve_selected_conflict_side(&mut self, use_theirs: bool, cx: &mut Context<Self>) {
        let Some(p) = self
            .active_tab()
            .and_then(|t| t.selected_files.first().cloned())
        else {
            return;
        };
        let msg = if use_theirs {
            self.t("toast.resolved_conflict_theirs").to_string()
        } else {
            self.t("toast.resolved_conflict_ours").to_string()
        };
        let busy = self.t("busy.resolving_conflict").to_string();
        self.run_async_git_op(
            busy,
            msg,
            move |repo| repo.resolve_conflict_side(&p, use_theirs),
            cx,
        );
    }
}
