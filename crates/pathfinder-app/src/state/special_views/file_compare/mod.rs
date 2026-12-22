mod actions;
mod block_actions;
mod commit;
mod edit;
pub(super) mod inline;
pub(super) mod inline_keys;
mod nav;
mod reload;

use crate::state::repo_tab::compute_file_diff;
use crate::state::{ActiveSpecialView, PathFinderApp, ToastKind};
use crate::ui::views::file_compare::file_compare_change_count;
use crate::ui::views::overview_ruler::compute_diff_overview_ruler;
use crate::ui::views::split_diff::{PendingSplitScroll, SplitScrollTarget};
use gpui_kit::{AsyncApp, Context, ScrollStrategy, WeakEntity};
use pathfinder_git::{DiffOptions, DiffScope};
use std::rc::Rc;

pub(super) fn file_compare_pane_labels(
    scope: &DiffScope,
    index_label: &str,
    worktree_label: &str,
) -> (String, String) {
    match scope {
        DiffScope::WorkingTreeVsIndex => (index_label.to_string(), worktree_label.to_string()),
        DiffScope::IndexVsHead => ("HEAD".to_string(), index_label.to_string()),
        DiffScope::WorkingTreeVsHead => ("HEAD".to_string(), worktree_label.to_string()),
        DiffScope::Commit(hash) => {
            let short: String = hash.chars().take(7).collect();
            (format!("{short}^"), short)
        }
        DiffScope::Range { base, target } => (base.clone(), target.clone()),
    }
}

pub(super) fn file_compare_side_contents(
    scope: &DiffScope,
    head: Option<String>,
    index: Option<String>,
    worktree: Option<String>,
) -> (String, String) {
    match scope {
        DiffScope::WorkingTreeVsIndex => (
            index.or(head).unwrap_or_default(),
            worktree.unwrap_or_default(),
        ),
        DiffScope::IndexVsHead => (head.unwrap_or_default(), index.unwrap_or_default()),
        DiffScope::WorkingTreeVsHead => (head.unwrap_or_default(), worktree.unwrap_or_default()),
        _ => (
            head.or(index).unwrap_or_default(),
            worktree.unwrap_or_default(),
        ),
    }
}

impl PathFinderApp {
    pub fn open_file_compare(&mut self, path: Option<String>, cx: &mut Context<Self>) {
        self.open_menu = None;
        self.context_menu = None;
        self.detail_windows.focus_special_view = true;

        let target = path.or_else(|| {
            self.active_tab()
                .and_then(|t| t.selected_files.first().cloned())
        });
        let Some(rel_path) = target else {
            let msg = self.t("toast.select_file_first").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        };

        let Some((repo, initial_scope)) = self.active_tab().map(|tab| {
            let entry = tab.status.entries.iter().find(|e| e.path == rel_path);
            let purely_staged = entry.is_some_and(|e| e.is_staged() && !e.is_unstaged());
            let has_unstaged = entry.is_some_and(pathfinder_git::FileStatusEntry::is_unstaged);
            let scope = if purely_staged {
                DiffScope::IndexVsHead
            } else if has_unstaged && tab.diff_scope == DiffScope::WorkingTreeVsHead {
                DiffScope::WorkingTreeVsHead
            } else if has_unstaged {
                DiffScope::WorkingTreeVsIndex
            } else if matches!(
                tab.diff_scope,
                DiffScope::WorkingTreeVsIndex
                    | DiffScope::IndexVsHead
                    | DiffScope::WorkingTreeVsHead
            ) {
                tab.diff_scope.clone()
            } else {
                DiffScope::WorkingTreeVsIndex
            };
            (tab.repo.clone(), scope)
        }) else {
            return;
        };

        let root = repo.root().to_path_buf();
        // Full-screen File Compare defaults to Full File mode independently of the Changes pane.
        let compact = false;
        let word_wrap = self.settings.diff_word_wrap;
        let opts = DiffOptions {
            context_lines: 100_000,
            ignore_whitespace: self.settings.ignore_whitespace,
            ignore_case: self.settings.diff_ignore_case,
            ignore_eol: self.settings.diff_ignore_eol,
            word_level: self.settings.word_level_diff,
            max_lines: self.settings.max_diff_lines,
        };
        let index_lbl = self.t("files.col_index").to_string();
        let wt_lbl = self.t("perspective.working_tree").to_string();
        let rp = rel_path.clone();
        let busy = self.tf("busy.loading_file_compare", &[("path", &rel_path)]);
        self.begin_job(busy, cx);

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let res = cx
                    .background_executor()
                    .spawn(async move {
                        let (effective_scope, diffs) =
                            compute_file_diff(&repo, Some(&rp), initial_scope, &opts);
                        let is_binary = diffs.first().is_some_and(|d| d.is_binary);
                        let overview_ruler = compute_diff_overview_ruler(diffs.first());
                        let (head, index, worktree) = if is_binary {
                            (None, None, None)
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
                    app.end_job(cx);
                    let (effective_scope, diffs, overview_ruler, head, index, worktree) = res;
                    let (left_label, right_label) =
                        file_compare_pane_labels(&effective_scope, &index_lbl, &wt_lbl);
                    let (left_content, right_content) =
                        file_compare_side_contents(&effective_scope, head, index, worktree);
                    let is_binary = diffs.first().is_some_and(|d| d.is_binary);
                    let has_changes = !is_binary && file_compare_change_count(diffs.first()) > 0;
                    let editing_right = !is_binary
                        && diffs.is_empty()
                        && matches!(
                            effective_scope,
                            DiffScope::WorkingTreeVsIndex | DiffScope::WorkingTreeVsHead
                        );
                    if let Some(tab) = app.tabs.iter_mut().find(|t| t.repo.root() == root) {
                        tab.special_view = ActiveSpecialView::FileCompare {
                            path: rel_path,
                            left_label,
                            right_label,
                            left_content,
                            right_content,
                            diffs,
                            scope: effective_scope,
                            current_change_idx: 0,
                            compact,
                            word_wrap,
                            editing_right,
                            editor_synced: false,
                            overview_ruler: Rc::new(overview_ruler),
                        };
                    }
                    if has_changes {
                        app.pending_file_compare_scroll
                            .set(Some(PendingSplitScroll {
                                target: SplitScrollTarget::Block(0),
                                strategy: ScrollStrategy::Center,
                            }));
                    } else {
                        app.pending_file_compare_scroll
                            .set(Some(PendingSplitScroll {
                                target: SplitScrollTarget::Top,
                                strategy: ScrollStrategy::Top,
                            }));
                        app.file_compare_scroll_handle
                            .scroll_to_item(0, ScrollStrategy::Top);
                    }
                    cx.notify();
                });
            },
        )
        .detach();
    }
}
