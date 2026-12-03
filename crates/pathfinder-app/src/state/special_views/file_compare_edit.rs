use crate::state::{ActiveSpecialView, PathFinderApp, ToastKind};
use gpui_kit::{AsyncApp, Context, WeakEntity, Window};
use pathfinder_git::{DiffLineKind, DiffScope, FileDiff};

pub(crate) fn file_compare_scope_editable(scope: &DiffScope) -> bool {
    matches!(
        scope,
        DiffScope::WorkingTreeVsIndex | DiffScope::WorkingTreeVsHead | DiffScope::IndexVsHead
    )
}

fn active_change_right_line(diffs: &[FileDiff], current_change_idx: usize) -> Option<usize> {
    let fd = diffs.first()?;
    let mut cluster_idx = 0usize;
    let mut first_found = None;
    for hunk in &fd.hunks {
        let mut in_cluster = false;
        for line in &hunk.lines {
            let changed = line.kind != DiffLineKind::Context;
            if changed && !in_cluster {
                let target = line
                    .new_lineno
                    .or(line.old_lineno)
                    .map(|n| n as usize)
                    .unwrap_or(1);
                if first_found.is_none() {
                    first_found = Some(target);
                }
                if cluster_idx == current_change_idx {
                    return Some(target);
                }
                cluster_idx += 1;
                in_cluster = true;
            } else if !changed {
                in_cluster = false;
            }
        }
    }
    first_found
}

impl PathFinderApp {
    /// Activates in-place live right-pane editing directly on the clicked line inside the
    /// diff view, keeping all syntax colors, diff highlights, Bezier connectors, and ruler intact.
    pub fn start_file_compare_edit_at_line(
        &mut self,
        target_line_1based: Option<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.hovered_gutter_block = None;
        let Some((text, was_synced, line_1b)) = self.active_tab_mut().and_then(|tab| {
            let ActiveSpecialView::FileCompare {
                scope,
                diffs,
                right_content,
                current_change_idx,
                editing_right,
                editor_synced,
                ..
            } = &mut tab.special_view
            else {
                return None;
            };
            let is_binary = diffs.first().is_some_and(|d| d.is_binary);
            if is_binary || !file_compare_scope_editable(scope) {
                return None;
            }
            let line = target_line_1based
                .or_else(|| active_change_right_line(diffs, *current_change_idx))
                .unwrap_or(1)
                .max(1);
            let prev_synced = *editor_synced;
            *editing_right = true;
            *editor_synced = true;
            Some((right_content.clone(), prev_synced, line))
        }) else {
            return;
        };

        if !was_synced {
            self.syncing_fc_editor = true;
            self.code_editor_input
                .update(cx, |s, cx| s.set_value(text, window, cx));
            self.syncing_fc_editor = false;
        }
        let zero_line = line_1b.saturating_sub(1);
        self.load_inline_line_at(zero_line, 0, true, window, cx);
        cx.notify();
    }

    /// Toggles in-place inline editing of the right pane inside File Compare.
    pub fn toggle_file_compare_edit_right(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let is_editing = self.active_tab().is_some_and(|t| {
            matches!(
                t.special_view,
                ActiveSpecialView::FileCompare {
                    editing_right: true,
                    ..
                }
            )
        });
        if is_editing {
            self.hovered_gutter_block = None;
            self.file_compare_editing_line = None;
            if let Some(tab) = self.active_tab_mut()
                && let ActiveSpecialView::FileCompare { editing_right, .. } = &mut tab.special_view
            {
                *editing_right = false;
            }
            window.focus(&self.focus_handle, cx);
            cx.notify();
        } else {
            self.start_file_compare_edit_at_line(None, window, cx);
        }
    }

    /// Saves edits from the right-pane editor off the UI thread (to disk for working-tree
    /// scopes or directly to the Git Index for `IndexVsHead`), then refreshes Git status & diff.
    pub fn save_file_compare_right(&mut self, cx: &mut Context<Self>) {
        let content = self.code_editor_input.read(cx).value().to_string();
        let Some((repo, root, rel_path, scope)) = self.active_tab().and_then(|t| {
            if let ActiveSpecialView::FileCompare { path, scope, .. } = &t.special_view {
                Some((
                    t.repo.clone(),
                    t.repo.root().to_path_buf(),
                    path.clone(),
                    scope.clone(),
                ))
            } else {
                None
            }
        }) else {
            return;
        };
        let is_index_scope = scope == DiffScope::IndexVsHead;
        let full = root.join(&rel_path);
        let rp_bg = rel_path.clone();
        let content_bg = content.clone();
        let ok_msg = if is_index_scope {
            self.t("toast.index_updated").to_string()
        } else {
            self.tf("toast.file_saved", &[("path", &rel_path)])
        };
        let busy = self.t("common.save").to_string();
        self.begin_job(busy, cx);

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let res: Result<(), String> = cx
                    .background_executor()
                    .spawn(async move {
                        if is_index_scope {
                            repo.write_index_content(&rp_bg, content_bg.as_bytes())
                                .map_err(|e| e.to_string())
                        } else {
                            if let Some(parent) = full.parent()
                                && !parent.as_os_str().is_empty()
                            {
                                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
                            }
                            std::fs::write(&full, content_bg.as_bytes()).map_err(|e| e.to_string())
                        }
                    })
                    .await;
                let _ = this.update(cx, |app, cx| {
                    app.end_job(cx);
                    match res {
                        Ok(()) => {
                            if let Some(tab) = app.tabs.iter_mut().find(|t| t.repo.root() == root)
                                && let ActiveSpecialView::FileCompare {
                                    path,
                                    right_content,
                                    editor_synced,
                                    ..
                                } = &mut tab.special_view
                                && *path == rel_path
                            {
                                *right_content = content;
                                *editor_synced = true;
                            }
                            app.refresh_active_repo_with_recount(false, cx);
                            app.reload_file_compare_async(cx);
                            app.notify_toast(ToastKind::Success, ok_msg, cx);
                        }
                        Err(err) => app.notify_toast(ToastKind::Error, err, cx),
                    }
                });
            },
        )
        .detach();
    }
}
