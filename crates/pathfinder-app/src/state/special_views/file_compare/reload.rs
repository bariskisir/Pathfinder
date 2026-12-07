use super::{file_compare_pane_labels, file_compare_side_contents};
use crate::state::repo_tab::compute_file_diff;
use crate::state::{ActiveSpecialView, PathFinderApp};
use crate::ui::views::file_compare::file_compare_change_count;
use crate::ui::views::overview_ruler::compute_diff_overview_ruler;
use gpui_kit::{AsyncApp, Context, WeakEntity};
use pathfinder_git::{DiffOptions, DiffScope};
use std::rc::Rc;

impl PathFinderApp {
    pub fn reload_file_compare_async(&mut self, cx: &mut Context<Self>) {
        let Some((repo, root, path, scope, compact, word_wrap)) =
            self.active_tab().and_then(|tab| {
                if let ActiveSpecialView::FileCompare {
                    path,
                    scope,
                    compact,
                    word_wrap,
                    ..
                } = &tab.special_view
                {
                    Some((
                        tab.repo.clone(),
                        tab.repo.root().to_path_buf(),
                        path.clone(),
                        scope.clone(),
                        *compact,
                        *word_wrap,
                    ))
                } else {
                    None
                }
            })
        else {
            return;
        };

        let opts = DiffOptions {
            context_lines: if compact {
                self.settings.diff_context_lines
            } else {
                100_000
            },
            ignore_whitespace: self.settings.ignore_whitespace,
            ignore_case: self.settings.diff_ignore_case,
            ignore_eol: self.settings.diff_ignore_eol,
            word_level: self.settings.word_level_diff,
            max_lines: self.settings.max_diff_lines,
        };
        let index_lbl = self.t("files.col_index").to_string();
        let wt_lbl = self.t("perspective.working_tree").to_string();
        let rp = path.clone();

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let res = cx
                    .background_executor()
                    .spawn(async move {
                        let (mut effective_scope, mut diffs) =
                            compute_file_diff(&repo, Some(&rp), scope.clone(), &opts);
                        if diffs.is_empty() && scope == DiffScope::IndexVsHead {
                            let wt = repo
                                .diff(&DiffScope::WorkingTreeVsIndex, Some(&rp), &opts)
                                .unwrap_or_default();
                            if !wt.is_empty() {
                                effective_scope = DiffScope::WorkingTreeVsIndex;
                                diffs = wt;
                            }
                        }
                        let is_binary = diffs.first().is_some_and(|d| d.is_binary);
                        let overview_ruler = compute_diff_overview_ruler(diffs.first());
                        let (head, index, worktree) = if is_binary {
                            (None, None, None)
                        } else if let DiffScope::Commit(h) = &effective_scope {
                            let l = repo
                                .read_commit_file_bytes(&format!("{h}^"), &rp)
                                .map(|b| String::from_utf8_lossy(&b).into_owned());
                            let r = repo
                                .read_commit_file_bytes(h, &rp)
                                .map(|b| String::from_utf8_lossy(&b).into_owned());
                            (l, None, r)
                        } else {
                            repo.read_index_editor_contents(&rp)
                                .unwrap_or((None, None, None))
                        };
                        (
                            effective_scope,
                            diffs,
                            overview_ruler,
                            head,
                            index,
                            worktree,
                        )
                    })
                    .await;

                let _ = this.update(cx, |app, cx| {
                    let (effective_scope, diffs, overview_ruler, head, index, worktree) = res;
                    if let Some(tab) = app.tabs.iter_mut().find(|t| t.repo.root() == root)
                        && let ActiveSpecialView::FileCompare {
                            path: cur_path,
                            left_label,
                            right_label,
                            left_content,
                            right_content,
                            diffs: cur_diffs,
                            scope: cur_scope,
                            current_change_idx,
                            word_wrap: cur_wrap,
                            editing_right: cur_editing,
                            editor_synced: cur_synced,
                            overview_ruler: cur_ruler,
                            ..
                        } = &mut tab.special_view
                        && *cur_path == path
                    {
                        *cur_scope = effective_scope;
                        let (ll, rl) = file_compare_pane_labels(cur_scope, &index_lbl, &wt_lbl);
                        let (lc, rc) = file_compare_side_contents(cur_scope, head, index, worktree);
                        *left_label = ll;
                        *right_label = rl;
                        *left_content = lc;
                        *right_content = rc;
                        if !*cur_editing {
                            *cur_synced = false;
                        }
                        let new_changes = file_compare_change_count(diffs.first());
                        let _ = cur_wrap;
                        if new_changes == 0 {
                            *current_change_idx = 0;
                        } else {
                            *current_change_idx = (*current_change_idx).min(new_changes - 1);
                        }
                        *cur_diffs = diffs;
                        *cur_ruler = Rc::new(overview_ruler);
                        let _ = word_wrap;
                        cx.notify();
                    }
                });
            },
        )
        .detach();
    }
}
