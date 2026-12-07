use super::file_compare_pane_labels;
use crate::state::{ActiveModal, ActiveSpecialView, PathFinderApp};
use crate::ui::views::file_compare::file_compare_change_count;
use crate::ui::views::overview_ruler::compute_diff_overview_ruler;
use crate::ui::views::split_diff::{PendingSplitScroll, SplitScrollTarget};
use gpui_kit::{AsyncApp, Context, ScrollStrategy, WeakEntity};
use pathfinder_git::{DiffOptions, DiffScope};
use std::rc::Rc;

impl PathFinderApp {
    /// Opens a file from Commit Details full-screen in File Compare (`<hash>^` vs `<hash>`).
    /// Closing File Compare returns directly back to the exact same Commit Details modal.
    pub fn open_commit_file_compare(
        &mut self,
        hash: String,
        rel_path: String,
        file_idx: usize,
        cx: &mut Context<Self>,
    ) {
        let Some(repo) = self.active_tab().map(|t| t.repo.clone()) else {
            return;
        };
        if self.detail_windows.enabled {
            self.detail_windows.focus_special_view = true;
        } else {
            self.return_commit_inspector = Some((hash.clone(), file_idx));
            self.modal = ActiveModal::None;
        }
        let root = repo.root().to_path_buf();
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
        let scope = DiffScope::Commit(hash.clone());
        let rp = rel_path.clone();
        let busy = self.tf("busy.loading_file_compare", &[("path", &rel_path)]);
        self.begin_job(busy, cx);

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let res = cx
                    .background_executor()
                    .spawn(async move {
                        let diffs = repo.diff(&scope, Some(&rp), &opts).unwrap_or_default();
                        let is_binary = diffs.first().is_some_and(|d| d.is_binary);
                        let ruler = compute_diff_overview_ruler(diffs.first());
                        let (left_c, right_c) = if is_binary {
                            (String::new(), String::new())
                        } else {
                            let l = repo
                                .read_commit_file_bytes(&format!("{hash}^"), &rp)
                                .map(|b| String::from_utf8_lossy(&b).into_owned())
                                .unwrap_or_default();
                            let r = repo
                                .read_commit_file_bytes(&hash, &rp)
                                .map(|b| String::from_utf8_lossy(&b).into_owned())
                                .unwrap_or_default();
                            (l, r)
                        };
                        (scope, diffs, ruler, left_c, right_c)
                    })
                    .await;

                let _ = this.update(cx, |app, cx| {
                    app.end_job(cx);
                    let (scope, diffs, ruler, left_content, right_content) = res;
                    let (left_label, right_label) =
                        file_compare_pane_labels(&scope, &index_lbl, &wt_lbl);
                    let has_changes = !diffs.first().is_some_and(|d| d.is_binary)
                        && file_compare_change_count(diffs.first()) > 0;
                    if let Some(tab) = app.tabs.iter_mut().find(|t| t.repo.root() == root) {
                        tab.special_view = ActiveSpecialView::FileCompare {
                            path: rel_path,
                            left_label,
                            right_label,
                            left_content,
                            right_content,
                            diffs,
                            scope,
                            current_change_idx: 0,
                            compact: false,
                            word_wrap,
                            editing_right: false,
                            editor_synced: false,
                            overview_ruler: Rc::new(ruler),
                        };
                    }
                    app.pending_file_compare_scroll
                        .set(Some(PendingSplitScroll {
                            target: if has_changes {
                                SplitScrollTarget::Block(0)
                            } else {
                                SplitScrollTarget::Top
                            },
                            strategy: if has_changes {
                                ScrollStrategy::Center
                            } else {
                                ScrollStrategy::Top
                            },
                        }));
                    cx.notify();
                });
            },
        )
        .detach();
    }
}
