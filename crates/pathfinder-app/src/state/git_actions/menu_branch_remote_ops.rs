use crate::state::{PathFinderApp, SshRemoteHint, ToastKind};
use gpui_kit::Context;
use pathfinder_git::MergeMode;

impl PathFinderApp {
    pub fn fast_forward_merge_selected(&mut self, cx: &mut Context<Self>) {
        self.open_menu = None;
        let target = self.active_tab().and_then(|t| {
            t.selected_branch
                .clone()
                .or_else(|| t.status.branch.upstream.clone())
        });
        let Some(branch) = target else {
            let msg = self.t("toast.select_branch_first").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        };
        let busy = self.tf("busy.merging", &[("branch", &branch)]);
        let ok = self.tf("toast.merged_branch", &[("branch", &branch)]);
        self.run_async_git_op(
            busy,
            ok,
            move |repo| repo.merge(&branch, MergeMode::FastForwardOnly, false),
            cx,
        );
    }

    pub fn prune_obsolete_worktrees_async(&mut self, cx: &mut Context<Self>) {
        self.open_menu = None;
        let busy = self.t("busy.pruning_worktrees").to_string();
        let ok = self.t("toast.worktrees_pruned").to_string();
        self.run_async_git_op(busy, ok, |repo| repo.prune_worktrees(), cx);
    }

    pub fn reset_submodules_async(&mut self, cx: &mut Context<Self>) {
        self.open_menu = None;
        let busy = self.t("busy.resetting_submodules").to_string();
        let ok = self.t("toast.submodules_reset").to_string();
        self.run_async_remote_git_op(
            busy,
            ok,
            SshRemoteHint::fetch(None),
            |repo| repo.reset_submodules(),
            cx,
        );
    }

    pub fn fetch_set_depth_async(
        &mut self,
        remote: Option<String>,
        depth: Option<u32>,
        cx: &mut Context<Self>,
    ) {
        self.open_menu = None;
        let busy = self.t("busy.fetching_depth").to_string();
        let ok = self.t("toast.depth_updated").to_string();
        let ssh_remote = remote.clone();
        self.run_async_remote_git_op(
            busy,
            ok,
            SshRemoteHint::fetch(ssh_remote),
            move |repo| repo.fetch_set_depth(remote.as_deref(), depth),
            cx,
        );
    }

    /// Performs a `--ff-only` merge of an explicit branch or commit reference.
    pub fn fast_forward_merge_ref(&mut self, target_ref: String, cx: &mut Context<Self>) {
        self.open_menu = None;
        let busy = self.tf("busy.merging", &[("branch", &target_ref)]);
        let ok = self.tf("toast.merged_branch", &[("branch", &target_ref)]);
        self.run_async_git_op(
            busy,
            ok,
            move |repo| repo.merge(&target_ref, MergeMode::FastForwardOnly, false),
            cx,
        );
    }

    /// Copies a commit's subject into the commit message box and opens the Commit dialog.
    pub fn use_commit_message_for_commit(
        &mut self,
        message: String,
        window: &mut gpui_kit::Window,
        cx: &mut Context<Self>,
    ) {
        self.commit_message_input
            .update(cx, |s, cx| s.set_value(message, window, cx));
        self.open_commit_dialog(cx);
    }

    /// Opens a repository-relative file with the OS default application.
    pub fn open_repo_file_default(&mut self, rel_path: &str, cx: &mut Context<Self>) {
        if let Some(tab) = self.active_tab() {
            let full = tab.repo.root().join(rel_path);
            if let Err(e) = pathfinder_core::open_file_default(&full) {
                self.notify_toast(ToastKind::Error, e.to_string(), cx);
            }
        }
    }

    /// Opens a repository-relative file in the user's configured code editor.
    pub fn open_repo_file_in_editor(&mut self, rel_path: &str, cx: &mut Context<Self>) {
        if let Some(tab) = self.active_tab() {
            let full = tab.repo.root().join(rel_path);
            if let Err(e) = pathfinder_core::open_in_editor(&full) {
                self.notify_toast(ToastKind::Error, e.to_string(), cx);
            }
        }
    }

    /// Reveals a repository-relative file in the host file manager.
    pub fn reveal_repo_file_in_explorer(&mut self, rel_path: &str, cx: &mut Context<Self>) {
        if let Some(tab) = self.active_tab() {
            let full = tab.repo.root().join(rel_path);
            if let Err(e) = pathfinder_core::reveal_in_file_manager(&full) {
                self.notify_toast(ToastKind::Error, e.to_string(), cx);
            }
        }
    }

    /// Opens a repository-relative file in Visual Studio Code.
    pub fn open_repo_file_in_vscode(&mut self, rel_path: &str, cx: &mut Context<Self>) {
        if let Some(tab) = self.active_tab() {
            let full = tab.repo.root().join(rel_path);
            if let Err(e) = pathfinder_core::open_in_vscode(&full) {
                self.notify_toast(ToastKind::Error, e.to_string(), cx);
            }
        }
    }
}
