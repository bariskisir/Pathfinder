use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use gpui_kit::{AppContext, Context, WeakEntity, Window};

impl PathFinderApp {
    /// Opens the Commit dialog and pre-selects staged files (or all modified tracked files
    /// when nothing is staged yet), matching desktop Git client conventions.
    pub fn open_commit_dialog(&mut self, cx: &mut Context<Self>) {
        self.open_menu = None;
        self.context_menu = None;
        if let Some(tab) = self.active_tab_mut() {
            tab.commit_checked_files.clear();
            let staged: Vec<String> = tab
                .status
                .entries
                .iter()
                .filter(|e| e.is_staged())
                .map(|e| e.path.clone())
                .collect();
            if !staged.is_empty() {
                for p in staged {
                    tab.commit_checked_files.insert(p);
                }
            } else {
                for e in tab
                    .status
                    .entries
                    .iter()
                    .filter(|e| e.is_unstaged() && !e.is_untracked() && !e.is_ignored())
                {
                    tab.commit_checked_files.insert(e.path.clone());
                }
            }
        }
        self.modal = ActiveModal::CommitDialog;
        cx.notify();
    }

    pub fn open_edit_commit_message_modal(
        &mut self,
        hash: String,
        short_hash: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_menu = None;
        self.context_menu = None;
        let Some(repo) = self.active_tab().map(|t| t.repo.clone()) else {
            return;
        };
        let wh = window.window_handle();
        let h_bg = hash.clone();
        self.begin_job(self.t("busy.loading_commit").to_string(), cx);
        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut gpui_kit::AsyncApp| {
                let msg = cx
                    .background_executor()
                    .spawn(async move { repo.commit_full_message(&h_bg) })
                    .await;
                let _ = cx.update_window(wh, |_, window, cx| {
                    let _ = this.update(cx, |app, cx| {
                        app.end_job(cx);
                        match msg {
                            Ok(full_msg) => {
                                app.code_editor_input.update(cx, |s, cx| {
                                    s.set_highlighter("", cx);
                                    s.set_value(full_msg, window, cx);
                                });
                                app.modal = ActiveModal::EditCommitMessage { hash, short_hash };
                                cx.notify();
                            }
                            Err(e) => app.notify_toast(ToastKind::Error, e.to_string(), cx),
                        }
                    });
                });
            },
        )
        .detach();
    }

    pub fn open_edit_commit_author_modal(
        &mut self,
        hash: String,
        short_hash: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_menu = None;
        self.context_menu = None;
        let Some(repo) = self.active_tab().map(|t| t.repo.clone()) else {
            return;
        };
        let wh = window.window_handle();
        let h_bg = hash.clone();
        self.begin_job(self.t("busy.loading_commit").to_string(), cx);
        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut gpui_kit::AsyncApp| {
                let info = cx
                    .background_executor()
                    .spawn(async move { repo.commit_author(&h_bg) })
                    .await;
                let _ = cx.update_window(wh, |_, window, cx| {
                    let _ = this.update(cx, |app, cx| {
                        app.end_job(cx);
                        match info {
                            Ok((name, email)) => {
                                app.open_modal_with_defaults(
                                    ActiveModal::EditCommitAuthor { hash, short_hash },
                                    ("Author Name", &name),
                                    ("Author Email", &email),
                                    ("", ""),
                                    window,
                                    cx,
                                );
                            }
                            Err(e) => app.notify_toast(ToastKind::Error, e.to_string(), cx),
                        }
                    });
                });
            },
        )
        .detach();
    }
}
