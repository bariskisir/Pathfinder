use crate::state::{ActiveSpecialView, PathFinderApp, ToastKind};
use gpui_kit::{AsyncApp, Context, WeakEntity};
use pathfinder_git::DiffScope;

impl PathFinderApp {
    pub fn open_file_history(&mut self, path: Option<String>, cx: &mut Context<Self>) {
        self.open_menu = None;
        self.detail_windows.focus_special_view = true;
        self.special_view_focus = crate::state::SplitFocusArea::List;
        let target = path.or_else(|| {
            self.active_tab()
                .and_then(|t| t.selected_files.first().cloned())
        });
        let Some(rel_path) = target else {
            let msg = self.t("toast.select_file_history").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        };
        let Some(repo) = self.active_tab().map(|t| t.repo.clone()) else {
            return;
        };
        let root = repo.root().to_path_buf();
        let opts = self.diff_options();
        let rp = rel_path.clone();
        let busy = self.tf("busy.loading_file_history", &[("path", &rel_path)]);
        self.begin_job(busy, cx);

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let res = cx
                    .background_executor()
                    .spawn(async move {
                        let commits = repo.file_history(&rp, 200)?;
                        let diffs = commits
                            .first()
                            .and_then(|c| {
                                repo.diff(&DiffScope::Commit(c.hash.clone()), Some(&rp), &opts)
                                    .ok()
                            })
                            .unwrap_or_default();
                        Ok::<_, pathfinder_git::GitError>((commits, diffs))
                    })
                    .await;

                let _ = this.update(cx, |app, cx| {
                    app.end_job(cx);
                    match res {
                        Ok((commits, selected_diffs)) => {
                            if let Some(tab) = app.tabs.iter_mut().find(|t| t.repo.root() == root) {
                                tab.special_view = ActiveSpecialView::FileHistory {
                                    path: rel_path,
                                    selected_idx: (!commits.is_empty()).then_some(0),
                                    commits,
                                    selected_diffs,
                                };
                            }
                            cx.notify();
                        }
                        Err(e) => app.notify_toast(ToastKind::Error, e.to_string(), cx),
                    }
                });
            },
        )
        .detach();
    }

    pub fn select_file_history_commit(&mut self, idx: usize, cx: &mut Context<Self>) {
        let opts = self.diff_options();
        let Some((repo, root, path, hash)) = self.active_tab_mut().and_then(|tab| {
            if let ActiveSpecialView::FileHistory {
                path,
                commits,
                selected_idx,
                ..
            } = &mut tab.special_view
                && let Some(commit) = commits.get(idx)
            {
                *selected_idx = Some(idx);
                Some((
                    tab.repo.clone(),
                    tab.repo.root().to_path_buf(),
                    path.clone(),
                    commit.hash.clone(),
                ))
            } else {
                None
            }
        }) else {
            return;
        };
        cx.notify();

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let diffs = cx
                    .background_executor()
                    .spawn(async move {
                        repo.diff(&DiffScope::Commit(hash), Some(&path), &opts)
                            .unwrap_or_default()
                    })
                    .await;
                let _ = this.update(cx, |app, cx| {
                    if let Some(tab) = app.tabs.iter_mut().find(|t| t.repo.root() == root)
                        && let ActiveSpecialView::FileHistory {
                            selected_idx,
                            selected_diffs,
                            ..
                        } = &mut tab.special_view
                        && *selected_idx == Some(idx)
                    {
                        *selected_diffs = diffs;
                        cx.notify();
                    }
                });
            },
        )
        .detach();
    }
}
