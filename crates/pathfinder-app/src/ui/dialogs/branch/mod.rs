mod branch_ops;
mod checkout_upstream;
mod git_flow;
mod git_flow_action;
mod merge;
mod rebase;
mod rebase_to_head;
mod reset;
mod tag;

use crate::state::{ActiveModal, PathFinderApp};
use gpui_kit::Context;
use pathfinder_core::PathFinderPalette;

pub fn render(
    app: &mut PathFinderApp,
    modal: ActiveModal,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    match modal {
        ActiveModal::CreateBranch => branch_ops::render_create_branch(app, p, cx),
        ActiveModal::CheckoutRef => checkout_upstream::render_checkout_ref(app, p, cx),
        ActiveModal::RenameBranch { old_name } => {
            branch_ops::render_rename_branch(app, old_name, p, cx)
        }
        ActiveModal::SetUpstream { branch } => {
            checkout_upstream::render_set_upstream(app, branch, p, cx)
        }
        ActiveModal::MergeBranch { mode, no_commit } => {
            merge::render_merge_branch(app, mode, no_commit, p, cx)
        }
        ActiveModal::RebaseBranch {
            autostash,
            rebase_merges,
        } => rebase::render_rebase_branch(app, autostash, rebase_merges, p, cx),
        ActiveModal::RebaseToHead { autostash } => {
            rebase_to_head::render_rebase_to_head(app, autostash, p, cx)
        }
        ActiveModal::ResetToRef { target: _, mode } => reset::render_reset_to_ref(app, mode, p, cx),
        ActiveModal::CreateTag {
            target,
            annotated,
            gpg_sign,
        } => tag::render_create_tag(app, target, annotated, gpg_sign, p, cx),
        ActiveModal::GitFlowConfig => git_flow::render_git_flow_config(app, p, cx),
        ActiveModal::GitFlowAction(kind) => {
            git_flow_action::render_git_flow_action(app, kind, p, cx)
        }
        _ => unreachable!(),
    }
}
