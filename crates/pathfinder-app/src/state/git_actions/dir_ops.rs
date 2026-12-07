use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use gpui_kit::Context;
use pathfinder_git::RepoOperationState;

impl PathFinderApp {
    pub fn stage_directory(&mut self, rel_dir: &str, cx: &mut Context<Self>) {
        let target = if rel_dir.is_empty() {
            ".".to_string()
        } else {
            rel_dir.to_string()
        };
        let busy = self.t("busy.staging").to_string();
        let ok = self.t("toast.staged_files").to_string();
        self.run_async_git_op(busy, ok, move |repo| repo.stage_files(&[target]), cx);
    }

    pub fn unstage_directory(&mut self, rel_dir: &str, cx: &mut Context<Self>) {
        let target = if rel_dir.is_empty() {
            ".".to_string()
        } else {
            rel_dir.to_string()
        };
        let busy = self.t("busy.unstaging").to_string();
        let ok = self.t("toast.unstaged_files").to_string();
        self.run_async_git_op(busy, ok, move |repo| repo.unstage_files(&[target]), cx);
    }

    pub fn confirm_discard_directory(&mut self, rel_dir: &str, cx: &mut Context<Self>) {
        let prefix = if rel_dir.is_empty() {
            String::new()
        } else {
            format!("{}/", rel_dir.trim_end_matches('/'))
        };
        let paths: Vec<String> = self
            .active_tab()
            .map(|t| {
                t.status
                    .entries
                    .iter()
                    .filter(|e| {
                        !e.is_unchanged()
                            && !e.is_ignored()
                            && (prefix.is_empty() || e.path.starts_with(&prefix))
                    })
                    .map(|e| e.path.clone())
                    .collect()
            })
            .unwrap_or_default();
        if paths.is_empty() {
            let msg = self.t("toast.no_changes_in_dir").to_string();
            self.notify_toast(ToastKind::Info, msg, cx);
            return;
        }
        if !self.settings.confirm_before_discard {
            self.execute_discard(&paths, false, cx);
            return;
        }
        self.discard_revert_to_head = true;
        self.discard_checked_paths = paths.iter().cloned().collect();
        self.modal = ActiveModal::DiscardConfirm { paths };
        cx.notify();
    }

    pub fn continue_in_progress_op(&mut self, cx: &mut Context<Self>) {
        let Some(op) = self.active_tab().map(|t| t.status.operation.clone()) else {
            return;
        };
        let busy = self.t("busy.continuing_op").to_string();
        let ok = self.t("toast.continued_op").to_string();
        self.run_async_git_op(
            busy,
            ok,
            move |repo| match op {
                RepoOperationState::Merging => repo.merge_continue(),
                RepoOperationState::Rebasing { .. } => repo.rebase_continue(),
                RepoOperationState::CherryPicking => repo.cherry_pick_continue(),
                RepoOperationState::Reverting => repo.revert_continue(),
                RepoOperationState::Bisecting | RepoOperationState::Normal => Ok(()),
            },
            cx,
        );
    }

    /// Opens a confirmation dialog before aborting an in-progress Merge/Rebase/Cherry-Pick/Revert/Bisect.
    pub fn request_abort_in_progress_op(&mut self, cx: &mut Context<Self>) {
        self.open_menu = None;
        let Some(op) = self.active_tab().map(|t| t.status.operation.clone()) else {
            return;
        };
        let kind = match op {
            RepoOperationState::Merging => "Merge",
            RepoOperationState::Rebasing { .. } => "Rebase",
            RepoOperationState::CherryPicking => "Cherry-Pick",
            RepoOperationState::Reverting => "Revert",
            RepoOperationState::Bisecting => "Bisect",
            RepoOperationState::Normal => return,
        };
        self.modal = ActiveModal::AbortOperationConfirm {
            kind: kind.to_string(),
        };
        cx.notify();
    }

    pub fn abort_in_progress_op(&mut self, cx: &mut Context<Self>) {
        let Some(op) = self.active_tab().map(|t| t.status.operation.clone()) else {
            return;
        };
        let busy = self.t("busy.aborting_op").to_string();
        let ok = self.t("toast.aborted_op").to_string();
        self.run_async_git_op(
            busy,
            ok,
            move |repo| match op {
                RepoOperationState::Merging => repo.merge_abort(),
                RepoOperationState::Rebasing { .. } => repo.rebase_abort(),
                RepoOperationState::CherryPicking => repo.cherry_pick_abort(),
                RepoOperationState::Reverting => repo.revert_abort(),
                RepoOperationState::Bisecting => repo.bisect_reset(),
                RepoOperationState::Normal => Ok(()),
            },
            cx,
        );
    }

    pub fn skip_rebase_step(&mut self, cx: &mut Context<Self>) {
        let busy = self.t("busy.skipping_rebase").to_string();
        let ok = self.t("toast.skipped_rebase").to_string();
        self.run_async_git_op(busy, ok, |repo| repo.rebase_skip(), cx);
    }
}
