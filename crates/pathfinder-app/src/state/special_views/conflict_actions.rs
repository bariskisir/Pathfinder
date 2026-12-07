use crate::state::{ActiveSpecialView, PathFinderApp, ToastKind};
use crate::ui::views::overview_ruler::compute_conflict_overview_ruler;
use gpui_kit::Context;
use pathfinder_git::{ConflictBlock, ConflictDocument, ConflictResolution};
use std::rc::Rc;

fn has_raw_conflict_markers(text: &str) -> bool {
    text.lines().any(|raw| {
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        line.starts_with("<<<<<<<")
            || line.starts_with(">>>>>>>")
            || (line.len() >= 7 && line.bytes().all(|b| b == b'='))
    })
}

fn delete_modify_chosen_side(doc: &ConflictDocument) -> Option<bool> {
    if doc.blocks.len() != 1 {
        return None;
    }
    let ConflictBlock::Conflict { resolution, .. } = &doc.blocks[0] else {
        return None;
    };
    match resolution {
        ConflictResolution::Ours if doc.ours_text.is_none() => Some(false),
        ConflictResolution::Theirs if doc.theirs_text.is_none() => Some(true),
        ConflictResolution::Unresolved
        | ConflictResolution::Ours
        | ConflictResolution::Theirs
        | ConflictResolution::Base
        | ConflictResolution::BothOursFirst
        | ConflictResolution::BothTheirsFirst
        | ConflictResolution::Custom(_) => None,
    }
}

impl PathFinderApp {
    pub fn toggle_conflict_manual_edit(&mut self, cx: &mut Context<Self>) {
        self.conflict_manual_edit = !self.conflict_manual_edit;
        if self.conflict_manual_edit {
            self.conflict_editor_synced = false;
        }
        cx.notify();
    }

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
        let manual = self.conflict_manual_edit;
        let manual_text = if manual {
            self.code_editor_input.read(cx).value().to_string()
        } else {
            String::new()
        };
        let Some((path, merged, unresolved, delete_side, next_conflict)) =
            self.active_tab().and_then(|t| {
                if let ActiveSpecialView::ConflictSolver(doc) = &t.special_view {
                    let next = t
                        .status
                        .conflict_paths()
                        .into_iter()
                        .find(|p| p != &doc.path);
                    let content = if manual {
                        manual_text.clone()
                    } else {
                        doc.render_merged_result()
                    };
                    let del_side = if manual {
                        None
                    } else {
                        delete_modify_chosen_side(doc)
                    };
                    Some((
                        doc.path.clone(),
                        content,
                        doc.unresolved_count(),
                        del_side,
                        next,
                    ))
                } else {
                    None
                }
            })
        else {
            return;
        };

        if mark_resolved && ((!manual && unresolved > 0) || has_raw_conflict_markers(&merged)) {
            let msg = self.t("toast.unresolved_conflicts_remain").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        }

        let busy = self.t("busy.saving_conflict").to_string();
        let ok = self.t("toast.conflict_saved").to_string();
        self.run_async_git_op_with_callback(
            busy,
            ok,
            move |repo| {
                if let Some(use_theirs) = delete_side {
                    repo.resolve_conflict_side(&path, use_theirs)
                } else {
                    repo.save_conflict_resolution(&path, &merged, mark_resolved)
                }
            },
            Some(Box::new(move |app, cx| {
                app.conflict_manual_edit = false;
                app.conflict_editor_synced = false;
                if let Some(next_path) = next_conflict {
                    app.open_conflict_solver(Some(next_path), cx);
                } else if let Some(tab) = app.active_tab_mut() {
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
