use super::Integration;
use crate::git::{GitError, GitRepository, GitResult, MergeMode};
use crate::state::{ActiveModal, PathFinderApp};
use gpui_kit::Context;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntegrationAction {
    MergeCommit,
    WorkingTree,
    Squash,
    Rebase,
}

impl IntegrationAction {
    pub fn operation(self) -> Integration {
        match self {
            Self::Rebase => Integration::Rebase,
            _ => Integration::Merge,
        }
    }

    pub fn run(self, repo: &GitRepository, hash: &str) -> GitResult<()> {
        match self {
            Self::MergeCommit => repo.merge(hash, MergeMode::NoFastForward, false),
            Self::WorkingTree => repo.merge(hash, MergeMode::NoFastForward, true),
            Self::Squash => repo.merge(hash, MergeMode::Squash, false),
            Self::Rebase => repo.rebase(hash, true),
        }
    }
}

impl PathFinderApp {
    pub(crate) fn submit_integration(&mut self, action: IntegrationAction, cx: &mut Context<Self>) {
        let ActiveModal::Integration(picker) = &self.modal else { return };
        if !picker.can_submit()
            || action.operation() != picker.operation
            || !self.active_tab().is_some_and(|tab| tab.repo.root() == picker.root)
        {
            return;
        }
        let Some(hash) = picker.selected().map(str::to_owned) else { return };
        let head = picker.head.clone();
        let (busy, done) = match picker.operation {
            Integration::Merge => ("busy.merging", "toast.merged"),
            Integration::Rebase => ("busy.rebasing", "toast.rebased"),
            Integration::CherryPick
            | Integration::Revert
            | Integration::Checkout
            | Integration::ResetAdvanced
            | Integration::Reset => return,
        };
        let args = [("target", crate::foundation::truncate_chars(&hash, 10))];
        let busy = self.tf(busy, &args);
        let done = self.tf(done, &args);
        self.modal = ActiveModal::None;
        self.run_async_git_op(
            busy,
            done,
            move |repo| {
                if repo.status(false)?.branch.oid != head {
                    return Err(GitError::InvalidInput("HEAD changed. Select the target again.".into()));
                }
                action.run(&repo, &hash)
            },
            cx,
        );
    }
}
