use crate::state::{ActiveModal, PathFinderApp, SshRemoteHint};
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
        let ssh_remote = Some(r.clone());
        self.run_async_remote_git_op(
            busy,
            ok,
            SshRemoteHint::push(ssh_remote),
            move |repo| repo.delete_remote_branch(&r, &b),
            cx,
        );
    }

    /// Removes only the local remote-tracking ref (`git branch -d -r <remote/branch>`)
    /// without deleting the branch on the remote server.
    pub fn delete_remote_tracking_ref(&mut self, remote_branch: &str, cx: &mut Context<Self>) {
        let rb = remote_branch.to_string();
        let busy = self.tf("busy.deleting_branch", &[("name", remote_branch)]);
        let ok = self.tf("toast.deleted_branch", &[("name", remote_branch)]);
        self.run_async_git_op(
            busy,
            ok,
            move |repo| repo.delete_remote_tracking_ref(&rb),
            cx,
        );
    }

    /// Opens the quick Reset confirmation dialog for resetting the active branch to `hash`.
    pub fn confirm_reset_commit(
        &mut self,
        hash: String,
        short_hash: String,
        cx: &mut Context<Self>,
    ) {
        let branch = self
            .active_tab()
            .map(|t| t.status.branch.display_name())
            .unwrap_or_else(|| "HEAD".to_string());
        self.open_menu = None;
        self.modal = ActiveModal::ResetConfirm {
            branch,
            hash,
            short_hash,
        };
        cx.notify();
    }

    pub fn delete_tag(&mut self, name: &str, cx: &mut Context<Self>) {
        let tag = name.to_string();
        let busy = self.tf("busy.deleting_tag", &[("name", &tag)]);
        let ok = self.tf("toast.deleted_tag", &[("name", &tag)]);
        self.run_async_git_op(busy, ok, move |repo| repo.delete_tag(&tag), cx);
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

    /// Cherry-picks multiple selected commits in chronological (oldest-first) order.
    pub fn cherry_pick_commits_async(&mut self, hashes: Vec<String>, cx: &mut Context<Self>) {
        if hashes.is_empty() {
            return;
        }
        let ordered = self.order_selected_commits_chronological(&hashes);
        let cnt = ordered.len().to_string();
        let busy = self.tf("busy.cherry_picking", &[("hash", &cnt)]);
        let ok = self.tf("toast.cherry_picked", &[("hash", &cnt)]);
        self.run_async_git_op(
            busy,
            ok,
            move |repo| repo.cherry_pick_with_options(&ordered, false, false),
            cx,
        );
    }

    /// Reverts multiple selected commits in reverse chronological (newest-first) order.
    pub fn revert_commits_async(&mut self, hashes: Vec<String>, cx: &mut Context<Self>) {
        if hashes.is_empty() {
            return;
        }
        let mut ordered = self.order_selected_commits_chronological(&hashes);
        ordered.reverse();
        let cnt = ordered.len().to_string();
        let busy = self.tf("busy.reverting", &[("hash", &cnt)]);
        let ok = self.tf("toast.reverted", &[("hash", &cnt)]);
        self.run_async_git_op(
            busy,
            ok,
            move |repo| {
                for h in &ordered {
                    repo.revert_commit(h, false)?;
                }
                Ok(())
            },
            cx,
        );
    }

    /// Orders commit hashes oldest-first according to the active log/journal listing.
    pub(crate) fn order_selected_commits_chronological(&self, hashes: &[String]) -> Vec<String> {
        let Some(tab) = self.active_tab() else {
            return hashes.to_vec();
        };
        let list = if !tab.log_graph.is_empty() {
            &tab.log_graph
        } else {
            &tab.journal
        };
        let mut indexed: Vec<(usize, String)> = hashes
            .iter()
            .map(|h| {
                let pos = list
                    .iter()
                    .position(|r| &r.commit.hash == h)
                    .unwrap_or(usize::MAX);
                (pos, h.clone())
            })
            .collect();
        // Higher index in log_graph/journal is older; sort descending for oldest-first.
        indexed.sort_by_key(|a| std::cmp::Reverse(a.0));
        indexed.into_iter().map(|(_, h)| h).collect()
    }
}
