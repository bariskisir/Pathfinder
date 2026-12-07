use crate::state::PathFinderApp;
use gpui_kit::Context;

impl PathFinderApp {
    pub fn checkout_ref(&mut self, target: &str, cx: &mut Context<Self>) {
        let tgt = target.to_string();
        let busy = self.tf("busy.checking_out", &[("target", &tgt)]);
        let ok = self.tf("toast.checked_out", &[("target", &tgt)]);
        self.run_async_git_op(busy, ok, move |repo| repo.checkout(&tgt), cx);
    }

    pub fn checkout_remote_branch(&mut self, remote_branch: &str, cx: &mut Context<Self>) {
        let rb = remote_branch.to_string();
        let local_name = remote_branch
            .split_once('/')
            .map(|(_, b)| b)
            .unwrap_or(remote_branch)
            .to_string();
        let busy = self.tf("busy.checking_out", &[("target", &local_name)]);
        let ok = self.tf("toast.checked_out", &[("target", &local_name)]);
        self.run_async_git_op(
            busy,
            ok,
            move |repo| repo.checkout_remote_branch(&rb, &local_name),
            cx,
        );
    }

    pub fn delete_branch(&mut self, name: &str, force: bool, cx: &mut Context<Self>) {
        let br = name.to_string();
        let busy = self.tf("busy.deleting_branch", &[("name", &br)]);
        let ok = self.tf("toast.deleted_branch", &[("name", &br)]);
        self.run_async_git_op(busy, ok, move |repo| repo.delete_branch(&br, force), cx);
    }

    pub fn delete_remote_branch(&mut self, remote_branch: &str, cx: &mut Context<Self>) {
        let Some((remote, branch)) = remote_branch.split_once('/') else {
            return;
        };
        let r = remote.to_string();
        let b = branch.to_string();
        let busy = self.tf("busy.deleting_branch", &[("name", remote_branch)]);
        let ok = self.tf("toast.deleted_branch", &[("name", remote_branch)]);
        self.run_async_git_op(busy, ok, move |repo| repo.delete_remote_branch(&r, &b), cx);
    }

    pub fn delete_tag(&mut self, name: &str, cx: &mut Context<Self>) {
        let tag = name.to_string();
        let busy = self.tf("busy.deleting_tag", &[("name", &tag)]);
        let ok = self.tf("toast.deleted_tag", &[("name", &tag)]);
        self.run_async_git_op(busy, ok, move |repo| repo.delete_tag(&tag), cx);
    }

    pub fn cherry_pick_commit(&mut self, hash: &str, cx: &mut Context<Self>) {
        self.cherry_pick_with_options(hash, false, false, cx);
    }

    pub fn cherry_pick_with_options(
        &mut self,
        hash: &str,
        no_commit: bool,
        append_sha: bool,
        cx: &mut Context<Self>,
    ) {
        let h = hash.to_string();
        let short = pathfinder_core::truncate_chars(&h, 7).to_string();
        let busy = self.tf("busy.cherry_picking", &[("hash", &short)]);
        let ok = self.tf("toast.cherry_picked", &[("hash", &short)]);
        self.run_async_git_op(
            busy,
            ok,
            move |repo| repo.cherry_pick_with_options(&[h], no_commit, append_sha),
            cx,
        );
    }

    pub fn revert_commit(&mut self, hash: &str, cx: &mut Context<Self>) {
        self.revert_commit_with_options(hash, false, cx);
    }

    pub fn revert_commit_with_options(
        &mut self,
        hash: &str,
        no_commit: bool,
        cx: &mut Context<Self>,
    ) {
        let h = hash.to_string();
        let short = pathfinder_core::truncate_chars(&h, 7).to_string();
        let busy = self.tf("busy.reverting", &[("hash", &short)]);
        let ok = self.tf("toast.reverted", &[("hash", &short)]);
        self.run_async_git_op(busy, ok, move |repo| repo.revert_commit(&h, no_commit), cx);
    }
}
