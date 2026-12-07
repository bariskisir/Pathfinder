use crate::state::{ActiveSpecialView, PathFinderApp, ToastKind};
use gpui_kit::{AsyncApp, Context, ScrollStrategy, WeakEntity};
use std::rc::Rc;

impl PathFinderApp {
    pub fn open_blame(
        &mut self,
        path: Option<String>,
        revision: Option<String>,
        cx: &mut Context<Self>,
    ) {
        self.open_menu = None;
        self.detail_windows.focus_special_view = true;
        self.blame_commit_picker_open = false;
        self.special_view_focus = if path.is_some() {
            crate::state::SplitFocusArea::Code
        } else {
            crate::state::SplitFocusArea::List
        };
        let Some(tab) = self.active_tab() else {
            return;
        };
        let repo = tab.repo.clone();
        let root = repo.root().to_path_buf();
        let (existing_tracked, existing_path, existing_commits) = match &tab.special_view {
            ActiveSpecialView::Blame {
                path: cur_p,
                tracked_files,
                file_commits,
                ..
            } => (
                (!tracked_files.is_empty()).then(|| (**tracked_files).clone()),
                Some(cur_p.clone()),
                (!file_commits.is_empty()).then(|| (**file_commits).clone()),
            ),
            _ => (None, None, None),
        };
        let selected_hint = path.or_else(|| {
            tab.selected_files.first().and_then(|p| {
                let is_untracked = tab
                    .status
                    .entries
                    .iter()
                    .find(|e| &e.path == p)
                    .is_some_and(pathfinder_git::FileStatusEntry::is_untracked);
                (!is_untracked).then(|| p.clone())
            })
        });

        let rev = revision.clone();
        let existing_path_bg = existing_path.clone();
        let busy = self.t("busy.loading_blame").to_string();
        self.begin_job(busy, cx);

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let res = cx
                    .background_executor()
                    .spawn(async move {
                        let tracked = match existing_tracked {
                            Some(files) => files,
                            None => repo.list_tracked_files()?,
                        };
                        if tracked.is_empty() {
                            return Ok::<_, pathfinder_git::GitError>((
                                tracked,
                                String::new(),
                                Vec::new(),
                                Vec::new(),
                            ));
                        }
                        let target_path = selected_hint
                            .filter(|p| tracked.iter().any(|t| t == p))
                            .or_else(|| tracked.first().cloned())
                            .unwrap_or_default();
                        let same_path = existing_path_bg.as_deref() == Some(target_path.as_str());
                        let commits = if target_path.is_empty() {
                            Vec::new()
                        } else if same_path && let Some(cached) = existing_commits {
                            cached
                        } else {
                            repo.file_history(&target_path, 200).unwrap_or_default()
                        };
                        let lines = if target_path.is_empty() {
                            Vec::new()
                        } else {
                            repo.blame(&target_path, rev.as_deref())?
                        };
                        Ok((tracked, target_path, lines, commits))
                    })
                    .await;

                let _ = this.update(cx, |app, cx| {
                    app.end_job(cx);
                    match res {
                        Ok((tracked, target_path, lines, commits)) => {
                            if tracked.is_empty() {
                                let msg = app.t("blame.no_tracked_files").to_string();
                                app.notify_toast(ToastKind::Info, msg, cx);
                                return;
                            }
                            if existing_path.as_deref() != Some(target_path.as_str()) {
                                app.blame_highlight_commit = None;
                            }
                            if let Some(tab) = app.tabs.iter_mut().find(|t| t.repo.root() == root) {
                                tab.special_view = ActiveSpecialView::Blame {
                                    path: target_path,
                                    revision,
                                    lines: Rc::new(lines),
                                    selected_line: Some(0),
                                    tracked_files: Rc::new(tracked),
                                    file_commits: Rc::new(commits),
                                };
                            }
                            app.blame_lines_scroll_handle
                                .scroll_to_item(0, ScrollStrategy::Top);
                            cx.notify();
                        }
                        Err(e) => app.notify_toast(ToastKind::Error, e.to_string(), cx),
                    }
                });
            },
        )
        .detach();
    }
}
