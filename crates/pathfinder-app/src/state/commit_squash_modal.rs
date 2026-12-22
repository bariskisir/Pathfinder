use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use gpui_kit::{AppContext, Context, WeakEntity, Window};

impl PathFinderApp {
    pub fn open_squash_commit_modal(
        &mut self,
        hash: String,
        short_hash: String,
        squash_to_head: bool,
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
                let combined = cx
                    .background_executor()
                    .spawn(async move {
                        if squash_to_head {
                            let head_msg = repo.commit_full_message("HEAD").unwrap_or_default();
                            let base_msg = repo.commit_full_message(&h_bg).unwrap_or_default();
                            if head_msg == base_msg {
                                base_msg
                            } else {
                                format!("{base_msg}\n\n{head_msg}")
                            }
                        } else {
                            let parent_msg = repo
                                .commit_full_message(&format!("{h_bg}^"))
                                .unwrap_or_default();
                            let cur_msg = repo.commit_full_message(&h_bg).unwrap_or_default();
                            if parent_msg.is_empty() {
                                cur_msg
                            } else {
                                format!("{parent_msg}\n\n{cur_msg}")
                            }
                        }
                    })
                    .await;
                let _ = cx.update_window(wh, |_, window, cx| {
                    let _ = this.update(cx, |app, cx| {
                        app.end_job(cx);
                        app.code_editor_input.update(cx, |s, cx| {
                            s.set_highlighter("", cx);
                            s.set_value(combined, window, cx);
                        });
                        app.modal = ActiveModal::SquashCommits {
                            hash,
                            short_hash,
                            squash_to_head,
                            selected_hashes: Vec::new(),
                        };
                        cx.notify();
                    });
                });
            },
        )
        .detach();
    }

    /// Opens the Squash dialog pre-populated with chronological messages for `selected_hashes`.
    pub fn open_squash_selected_commits_modal(
        &mut self,
        selected_hashes: Vec<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if selected_hashes.len() < 2 {
            if let Some(hash) = selected_hashes.into_iter().next() {
                let short = pathfinder_core::truncate_chars(&hash, 7).to_string();
                self.open_squash_commit_modal(hash, short, false, window, cx);
            }
            return;
        }
        self.open_menu = None;
        self.context_menu = None;
        let Some(repo) = self.active_tab().map(|t| t.repo.clone()) else {
            return;
        };
        let wh = window.window_handle();
        let hashes_bg = selected_hashes.clone();
        let primary_hash = selected_hashes.first().cloned().unwrap_or_default();
        let primary_short = pathfinder_core::truncate_chars(&primary_hash, 7).to_string();
        self.begin_job(self.t("busy.loading_commit").to_string(), cx);
        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut gpui_kit::AsyncApp| {
                let combined = cx
                    .background_executor()
                    .spawn(async move { repo.combined_messages_for_commits(&hashes_bg) })
                    .await;
                let _ = cx.update_window(wh, |_, window, cx| {
                    let _ = this.update(cx, |app, cx| {
                        app.end_job(cx);
                        app.code_editor_input.update(cx, |s, cx| {
                            s.set_highlighter("", cx);
                            s.set_value(combined, window, cx);
                        });
                        app.modal = ActiveModal::SquashCommits {
                            hash: primary_hash,
                            short_hash: primary_short,
                            squash_to_head: false,
                            selected_hashes,
                        };
                        cx.notify();
                    });
                });
            },
        )
        .detach();
    }

    /// Executes multi-commit squash off the UI thread and clears stale multi-selection hashes.
    pub fn squash_selected_commits_async(
        &mut self,
        selected_hashes: Vec<String>,
        new_message: String,
        cx: &mut Context<Self>,
    ) {
        if new_message.trim().is_empty() {
            let msg = self.t("toast.commit_message_required").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        }
        self.modal = ActiveModal::None;
        if let Some(tab) = self.active_tab_mut() {
            tab.selected_commit_hashes.clear();
            tab.commit_selection_anchor = None;
        }
        let busy = self.t("busy.squashing_commits").to_string();
        let ok = self.t("toast.squashed_commits").to_string();
        self.run_async_git_op(
            busy,
            ok,
            move |repo| repo.squash_selected_commits(&selected_hashes, &new_message),
            cx,
        );
    }
}
