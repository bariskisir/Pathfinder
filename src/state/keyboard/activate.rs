use crate::state::{ActiveSpecialView, FocusedPane, PathFinderApp, RightLowerTab};
use gpui_kit::{Context, Window};

impl PathFinderApp {
    pub fn activate_selection(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.has_blocking_main_modal() || self.open_menu.is_some() || self.context_menu.is_some() {
            return;
        }
        let in_special_win = if self.detail_windows.enabled { self.is_special_view_window(window) } else { true };
        if in_special_win
            && let Some(special) = self.active_tab().map(|t| t.special_view.clone())
            && !matches!(special, ActiveSpecialView::None)
        {
            match special {
                ActiveSpecialView::Blame { lines, selected_line: Some(idx), .. } => {
                    if let Some(line) = lines.get(idx)
                        && !line.commit_hash.chars().all(|c| c == '0')
                    {
                        self.inspect_commit_popup(line.commit_hash.clone(), cx);
                    }
                }
                ActiveSpecialView::GrepSearch { matches, selected_idx: Some(idx), .. } => {
                    if let Some(m) = matches.get(idx) {
                        self.open_blame(Some(m.path.clone()), None, cx);
                    }
                }
                ActiveSpecialView::Investigate { entries, selected_idx: Some(idx), .. } => {
                    if let Some(e) = entries.get(idx) {
                        self.inspect_commit_popup(e.hash.clone(), cx);
                    }
                }
                ActiveSpecialView::Reflog { entries, selected_idx: Some(idx) } => {
                    if let Some(e) = entries.get(idx) {
                        self.inspect_commit_popup(e.hash.clone(), cx);
                    }
                }
                _ => {}
            }
            return;
        }

        match self.focused_pane {
            FocusedPane::Files => {
                let Some((path, is_conflict)) = self.active_tab().and_then(|tab| {
                    let path = tab.selected_files.first()?.clone();
                    let is_conflict =
                        tab.status.entries.iter().find(|e| e.path == path).is_some_and(|e| e.is_conflict);
                    Some((path, is_conflict))
                }) else {
                    return;
                };
                if is_conflict {
                    self.open_conflict_solver(Some(path), cx);
                } else {
                    self.open_file_compare(Some(path), cx);
                }
            }

            FocusedPane::Branches => {
                enum BranchAct {
                    Local(String),
                    Remote(String),
                    Tag(String),
                    None,
                }
                let act = self
                    .active_tab()
                    .map(|tab| {
                        if let Some(br_name) = &tab.selected_branch {
                            if let Some(info) = tab.branches.iter().find(|b| &b.name == br_name) {
                                if info.is_remote {
                                    BranchAct::Remote(br_name.clone())
                                } else if !info.is_current {
                                    BranchAct::Local(br_name.clone())
                                } else {
                                    BranchAct::None
                                }
                            } else {
                                BranchAct::Local(br_name.clone())
                            }
                        } else if let Some(tag) = &tab.selected_tag {
                            BranchAct::Tag(tag.clone())
                        } else {
                            BranchAct::None
                        }
                    })
                    .unwrap_or(BranchAct::None);
                match act {
                    BranchAct::Local(name) => self.checkout_ref(&name, cx),
                    BranchAct::Remote(name) => self.checkout_remote_branch(&name, cx),
                    BranchAct::Tag(tag) => self.checkout_ref(&tag, cx),
                    BranchAct::None => {}
                }
            }

            FocusedPane::LogGraph => {
                if let Some(hash) = self.active_tab().and_then(|t| t.selected_commit_hash.clone()) {
                    self.inspect_commit_popup(hash, cx);
                }
            }

            FocusedPane::WorkflowGraph => {
                if let Some(hash) = self.active_tab().and_then(|t| {
                    (!t.workflow_show_working_tree).then(|| t.selected_commit_hash.clone()).flatten()
                }) {
                    self.inspect_commit_popup(hash, cx);
                }
            }

            FocusedPane::Journal => {
                enum JAct {
                    Commit(String),
                    Stash(String),
                    None,
                }
                let act = self
                    .active_tab()
                    .map(|tab| match tab.right_lower_tab {
                        RightLowerTab::Journal => {
                            tab.selected_commit_hash.clone().map(JAct::Commit).unwrap_or(JAct::None)
                        }
                        RightLowerTab::Stashes => tab
                            .previewing_stash
                            .clone()
                            .or_else(|| tab.stashes.first().map(|s| s.selector.clone()))
                            .map(JAct::Stash)
                            .unwrap_or(JAct::None),
                    })
                    .unwrap_or(JAct::None);
                match act {
                    JAct::Commit(hash) => self.inspect_commit_popup(hash, cx),
                    JAct::Stash(sel) => self.preview_stash_diff(&sel, cx),
                    JAct::None => {}
                }
            }

            FocusedPane::Repositories => {
                if let Some(path) = self.selected_repo_path.clone() {
                    self.open_repo_bookmark(&path, cx);
                }
            }

            FocusedPane::CommitFiles => {
                if let Some((hash, path, fidx)) = self.active_tab().and_then(|t| {
                    let hash = t.selected_commit_hash.clone()?;
                    let fidx = t.selected_commit_file_idx;
                    let path = t.selected_commit_files.get(fidx)?.path.clone();
                    Some((hash, path, fidx))
                }) {
                    self.open_commit_file_compare(hash, path, fidx, cx);
                }
            }

            FocusedPane::Commit | FocusedPane::Output | FocusedPane::Changes | FocusedPane::CommitDiff => {}
        }
    }
}
