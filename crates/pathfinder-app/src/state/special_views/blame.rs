use crate::state::{ActiveSpecialView, PathFinderApp, ToastKind};
use gpui_kit::{AsyncApp, Context, WeakEntity};
use std::rc::Rc;

impl PathFinderApp {
    pub fn open_blame(
        &mut self,
        path: Option<String>,
        revision: Option<String>,
        cx: &mut Context<Self>,
    ) {
        self.open_menu = None;
        let Some(tab) = self.active_tab() else {
            return;
        };
        let repo = tab.repo.clone();
        let root = repo.root().to_path_buf();
        let existing_tracked: Option<Rc<Vec<String>>> = match &tab.special_view {
            ActiveSpecialView::Blame { tracked_files, .. } if !tracked_files.is_empty() => {
                Some(tracked_files.clone())
            }
            _ => None,
        };
        let selected_hint = path.or_else(|| {
            tab.selected_files.first().and_then(|p| {
                // Only auto-select a file from status if it is tracked (not untracked).
                let is_untracked = tab
                    .status
                    .entries
                    .iter()
                    .find(|e| &e.path == p)
                    .is_some_and(|e| e.is_untracked());
                (!is_untracked).then(|| p.clone())
            })
        });

        let rev = revision.clone();
        let busy = self.t("busy.loading_blame").to_string();
        self.begin_job(busy, cx);

        let cached_files_bg = existing_tracked.as_ref().map(|rc| (**rc).clone());

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let res = cx
                    .background_executor()
                    .spawn(async move {
                        let tracked = match cached_files_bg {
                            Some(files) => files,
                            None => repo.list_tracked_files()?,
                        };
                        if tracked.is_empty() {
                            return Ok::<_, pathfinder_git::GitError>((
                                tracked,
                                String::new(),
                                Vec::new(),
                            ));
                        }
                        let target_path = selected_hint
                            .filter(|p| tracked.iter().any(|t| t == p))
                            .or_else(|| tracked.first().cloned())
                            .unwrap_or_default();
                        let lines = if target_path.is_empty() {
                            Vec::new()
                        } else {
                            repo.blame(&target_path, rev.as_deref())?
                        };
                        Ok((tracked, target_path, lines))
                    })
                    .await;

                let _ = this.update(cx, |app, cx| {
                    app.end_job(cx);
                    match res {
                        Ok((tracked, target_path, lines)) => {
                            if tracked.is_empty() {
                                let msg = app.t("blame.no_tracked_files").to_string();
                                app.notify_toast(ToastKind::Info, msg, cx);
                                return;
                            }
                            if let Some(tab) = app.tabs.iter_mut().find(|t| t.repo.root() == root) {
                                tab.special_view = ActiveSpecialView::Blame {
                                    path: target_path,
                                    revision,
                                    lines: Rc::new(lines),
                                    selected_line: Some(0),
                                    tracked_files: Rc::new(tracked),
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
}
