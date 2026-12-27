use crate::git::ResetMode;
use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use gpui_kit::{Context, Window};

impl PathFinderApp {
    pub(crate) fn can_rewrite_commit(&self, hash: &str) -> bool {
        self.settings.allow_modifying_pushed_commits
            || self.active_tab().is_some_and(|tab| {
                tab.remotes.is_empty()
                    || tab
                        .log_commits
                        .iter()
                        .chain(tab.journal.iter().map(|row| &row.commit))
                        .any(|entry| entry.hash == hash && entry.unpushed)
            })
    }

    fn require_selected_commit(
        &mut self,
        cx: &mut Context<Self>,
    ) -> Option<super::commit_shortcuts::SelectedCommitSummary> {
        let selection = self.selected_commit_summary();
        if selection.is_none() {
            self.notify_toast(ToastKind::Warning, self.t("toast.select_commit_first").to_owned(), cx);
        }
        selection
    }

    pub fn shortcut_cherry_pick_selected(&mut self, cx: &mut Context<Self>) {
        self.dismiss_popups();
        let Some(c) = self.require_selected_commit(cx) else { return };
        self.request_transfer(c.hash, c.subject, c.selected_hashes, false, cx);
    }

    pub fn shortcut_revert_selected(&mut self, cx: &mut Context<Self>) {
        self.dismiss_popups();
        let Some(c) = self.require_selected_commit(cx) else {
            return;
        };
        self.request_transfer(c.hash, c.subject, c.selected_hashes, true, cx);
    }

    pub(crate) fn request_transfer(
        &mut self,
        hash: String,
        subject: String,
        mut hashes: Vec<String>,
        revert: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(origin) = self.active_session() else {
            return;
        };
        if !hashes.contains(&hash) {
            hashes = vec![hash.clone()];
        }
        if !self.settings.confirm_pick_or_revert {
            self.execute_transfer(hashes, revert, cx);
        } else if hashes.len() > 1 {
            self.modal = ActiveModal::ConfirmTransfer { hashes, revert, origin };
            cx.notify();
        } else if revert {
            self.open_revert_commit_modal(hash, subject, cx);
        } else {
            self.modal = ActiveModal::CherryPickOptions { hash, subject, no_commit: false, append_sha: false };
            cx.notify();
        }
    }

    pub(crate) fn execute_transfer(&mut self, hashes: Vec<String>, revert: bool, cx: &mut Context<Self>) {
        self.modal = ActiveModal::None;
        if revert {
            self.revert_commits_async(hashes, cx);
        } else {
            self.cherry_pick_commits_async(hashes, cx);
        }
    }

    pub fn shortcut_squash_selected(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.dismiss_popups();
        let Some(c) = self.require_selected_commit(cx) else { return };
        if c.selected_hashes.len() >= 2 {
            self.open_squash_selected_commits_modal(c.selected_hashes, window, cx);
        } else {
            self.open_squash_commit_modal(c.hash, c.short_hash, false, window, cx);
        }
    }

    pub fn shortcut_add_branch(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.active_tab().is_none() {
            return;
        }
        self.dismiss_popups();
        let start =
            if self.is_commit_focus_context() { self.selected_commit_summary().map(|c| c.hash) } else { None }
                .unwrap_or_else(|| "HEAD".to_string());
        self.open_modal(ActiveModal::CreateBranch, &["", &start], window, cx);
    }

    pub fn shortcut_add_tag(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.active_tab().is_none() {
            return;
        }
        self.dismiss_popups();
        let target =
            if self.is_commit_focus_context() { self.selected_commit_summary().map(|c| c.hash) } else { None };
        let target_str = target.as_deref().unwrap_or("HEAD").to_string();
        self.open_modal(
            ActiveModal::CreateTag { target, annotated: true, gpg_sign: false },
            &["v0.1.0", "", &target_str],
            window,
            cx,
        );
    }

    pub fn shortcut_reset_selected(&mut self, cx: &mut Context<Self>) {
        self.dismiss_popups();
        if self.is_commit_focus_context()
            && let Some(c) = self.selected_commit_summary()
        {
            self.confirm_reset_commit(c.hash, c.short_hash, cx);
            return;
        }
        let (hash, short) = self
            .active_tab()
            .and_then(|tab| tab.status.branch.oid.clone())
            .map(|oid| {
                let s = crate::foundation::truncate_chars(&oid, 8).to_string();
                (oid, s)
            })
            .unwrap_or_else(|| ("HEAD".to_string(), "HEAD".to_string()));
        self.confirm_reset_commit(hash, short, cx);
    }

    pub fn shortcut_reset_advanced_selected(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.dismiss_popups();
        let target =
            if self.is_commit_focus_context() { self.selected_commit_summary().map(|c| c.hash) } else { None }
                .unwrap_or_else(|| "HEAD".to_string());
        self.open_modal(
            ActiveModal::ResetToRef { target: target.clone(), mode: ResetMode::Mixed },
            &[&target],
            window,
            cx,
        );
    }

    pub fn shortcut_use_commit_message(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.dismiss_popups();
        let Some(c) = self.require_selected_commit(cx) else { return };
        self.use_commit_message_for_commit(c.subject, window, cx);
    }
}
