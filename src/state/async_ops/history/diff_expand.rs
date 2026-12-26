use crate::git::{DiffScope, FileDiff, expand_file_diff_gap, parse_file_lines_for_context};
use crate::state::PathFinderApp;
use crate::ui::views::overview_ruler::compute_diff_overview_ruler;
use gpui_kit::{AsyncApp, Context, WeakEntity};
use std::rc::Rc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffExpandTarget {
    WorkingTree,
    Commit,
}

impl PathFinderApp {
    pub fn expand_diff_hidden_gap(&mut self, target: DiffExpandTarget, gap_idx: usize, cx: &mut Context<Self>) {
        let Some((repo, session, expected_gen, scope, path, expected_hash)) = (match target {
            DiffExpandTarget::WorkingTree => self.active_tab().and_then(|tab| {
                let fd = tab.current_diffs.first()?;
                Some((
                    tab.repo.clone(),
                    tab.session_id,
                    self.diff_gen,
                    tab.diff_scope.clone(),
                    fd.display_path().to_string(),
                    None,
                ))
            }),
            DiffExpandTarget::Commit => self.active_tab().and_then(|tab| {
                let hash = tab.selected_commit_hash.clone()?;
                let fd = tab.selected_commit_diffs.first()?;
                Some((
                    tab.repo.clone(),
                    tab.session_id,
                    self.commit_file_gen,
                    DiffScope::Commit(hash.clone()),
                    fd.display_path().to_string(),
                    Some(hash),
                ))
            }),
        }) else {
            return;
        };

        let scope_for_bg = scope.clone();
        let path_for_bg = path.clone();
        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let file_lines = cx
                .background_executor()
                .spawn(async move {
                    let bytes = repo.read_file_bytes_for_diff_scope(&scope_for_bg, &path_for_bg)?;
                    Some(parse_file_lines_for_context(&bytes))
                })
                .await;

            let Some(lines) = file_lines else {
                return;
            };
            let _ = this.update(cx, |app, cx| {
                let Some(tab) = app.tabs.iter_mut().find(|t| t.session_id == session) else {
                    return;
                };
                match target {
                    DiffExpandTarget::WorkingTree => {
                        if app.diff_gen != expected_gen || tab.diff_scope != scope {
                            return;
                        }
                        if tab.current_diffs.first().map(FileDiff::display_path) != Some(path.as_str()) {
                            return;
                        }
                        let mut next_diffs = (*tab.current_diffs).clone();
                        if next_diffs.first_mut().is_some_and(|fd| expand_file_diff_gap(fd, gap_idx, &lines)) {
                            tab.selected_diff_lines.clear();
                            tab.current_diffs = Rc::new(next_diffs);
                            cx.notify();
                        }
                    }
                    DiffExpandTarget::Commit => {
                        if app.commit_file_gen != expected_gen || tab.selected_commit_hash != expected_hash {
                            return;
                        }
                        if tab.selected_commit_diffs.first().map(FileDiff::display_path) != Some(path.as_str()) {
                            return;
                        }
                        let mut next_diffs = (*tab.selected_commit_diffs).clone();
                        if next_diffs.first_mut().is_some_and(|fd| expand_file_diff_gap(fd, gap_idx, &lines)) {
                            let diffs_rc = Rc::new(next_diffs);
                            tab.selected_commit_overview_ruler =
                                Rc::new(compute_diff_overview_ruler(diffs_rc.first()));
                            tab.selected_commit_diffs = diffs_rc;
                            cx.notify();
                        }
                    }
                }
            });
        })
        .detach();
    }
}
