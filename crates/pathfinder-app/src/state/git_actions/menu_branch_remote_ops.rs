use crate::state::{PathFinderApp, ToastKind};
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
        self.run_async_git_op(busy, ok, |repo| repo.reset_submodules(), cx);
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
        self.run_async_git_op(
            busy,
            ok,
            move |repo| repo.fetch_set_depth(remote.as_deref(), depth),
            cx,
        );
    }
}
