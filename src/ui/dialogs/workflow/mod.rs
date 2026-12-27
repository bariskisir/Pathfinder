mod cherry_pick;
#[path = "commit/commit_controls.rs"]
mod commit_controls;
#[path = "commit/commit_dialog.rs"]
mod commit_dialog;
#[path = "commit/commit_files_list.rs"]
mod commit_files_list;
#[path = "commit/commit_inspector.rs"]
mod commit_inspector;
#[path = "confirm/confirm_branch_tag.rs"]
mod confirm_branch_tag;
#[path = "confirm/confirm_exit.rs"]
mod confirm_exit;
#[path = "confirm/confirm_ops.rs"]
mod confirm_ops;
#[path = "confirm/confirm_stash.rs"]
mod confirm_stash;
mod fetch_options;
#[path = "inspector/inspector_controls.rs"]
mod inspector_controls;
#[path = "inspector/inspector_file_bar.rs"]
mod inspector_file_bar;
#[path = "inspector/inspector_files.rs"]
mod inspector_files;
#[path = "inspector/inspector_footer.rs"]
mod inspector_footer;
#[path = "inspector/inspector_header.rs"]
mod inspector_header;
mod pull_options;
mod revert_reword;
#[path = "stash/stash_inspector.rs"]
mod stash_inspector;
#[path = "stash/stash_inspector_files.rs"]
mod stash_inspector_files;
#[path = "stash/stash_inspector_footer.rs"]
mod stash_inspector_footer;

use crate::foundation::PathFinderPalette;
use crate::state::{ActiveModal, PathFinderApp};
use gpui_kit::Context;

pub fn render(
    app: &mut PathFinderApp,
    modal: ActiveModal,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    match modal {
        ActiveModal::PullOptions { mode, autostash, prune } => {
            pull_options::render(app, mode, autostash, prune, p, cx)
        }
        ActiveModal::FetchOptions { all_remotes, prune, tags } => {
            fetch_options::render(app, all_remotes, prune, tags, p, cx)
        }
        ActiveModal::CommitDialog => commit_dialog::render(app, p, cx),
        ActiveModal::DeleteBranchConfirm { name, is_remote, force } => {
            confirm_branch_tag::render_delete_branch(app, name, is_remote, force, p, cx)
        }
        ActiveModal::DeleteTagConfirm { name } => confirm_branch_tag::render_delete_tag(app, name, p, cx),
        ActiveModal::DropStashConfirm { selector, message } => {
            confirm_stash::render_drop_stash(app, selector, message, p, cx)
        }
        ActiveModal::ClearStashesConfirm => confirm_ops::render_clear_stashes_confirm(app, p, cx),
        ActiveModal::PushConfirm { branch, remote, target, origin } => {
            confirm_ops::render_push_confirm(app, branch, remote, target, origin, p, cx)
        }
        ActiveModal::ResetConfirm { branch, hash, short_hash } => {
            confirm_ops::render_reset_confirm(app, branch, hash, short_hash, p, cx)
        }
        ActiveModal::UndoLastCommitConfirm { subject } => {
            confirm_ops::render_undo_last_commit_confirm(app, subject, p, cx)
        }
        ActiveModal::AbortOperationConfirm { kind } => {
            confirm_ops::render_abort_operation_confirm(app, kind, p, cx)
        }
        ActiveModal::ExitConfirm => confirm_exit::render_exit_confirm(app, p, cx),
        ActiveModal::StashBranch { selector } => confirm_stash::render_stash_branch(app, selector, p, cx),
        ActiveModal::CherryPickOptions { hash, subject, no_commit, append_sha } => {
            cherry_pick::render(app, hash, subject, no_commit, append_sha, p, cx)
        }
        ActiveModal::SelectMainline(plan) => cherry_pick::select_parent(app, *plan, p, cx),
        ActiveModal::RevertOptions { hash, subject, no_commit, mainline, parent_hashes } => {
            revert_reword::render_revert(
                app,
                revert_reword::RevertDialogArgs { hash, subject, no_commit, mainline, parent_hashes },
                p,
                cx,
            )
        }
        ActiveModal::CommitInspector { hash, selected_file_idx } => {
            commit_inspector::render(app, hash, selected_file_idx, p, cx)
        }
        ActiveModal::StashInspector { selector, message, selected_file_idx } => {
            stash_inspector::render(app, selector, message, selected_file_idx, p, cx)
        }
        ActiveModal::RebaseReword { item_idx, short_hash } => {
            revert_reword::render_rebase_reword(app, item_idx, short_hash, p, cx)
        }
        _ => unreachable!(),
    }
}
