mod commit_edit;
mod file_ops;
mod ignore_stash;
mod log_select;
mod modify_split;
mod push_upto;
mod save_delete_tag;
mod scan_repos;
mod squash;

use crate::state::{ActiveModal, PathFinderApp};
use gpui_kit::{Context, IntoElement, div};
use pathfinder_core::PathFinderPalette;

/// Dedicated modal renderer for History Rewriting (Edit Message, Edit Author,
/// Squash Commits, Push Up To Commit, Select Message from Log), File Operations
/// (Rename/Move File, Delete File, Edit `.gitignore`, Save File from Commit),
/// Stash Rename, Delete Remote Tag, and Directory Repository Scanner.
pub fn render(
    app: &mut PathFinderApp,
    modal: ActiveModal,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    match modal {
        ActiveModal::EditCommitMessage { hash, short_hash } => {
            commit_edit::render_edit_commit_message(app, hash, short_hash, p, cx)
        }
        ActiveModal::EditCommitAuthor { hash, short_hash } => {
            commit_edit::render_edit_commit_author(app, hash, short_hash, p, cx)
        }
        ActiveModal::ModifyOrSplitCommit {
            hash,
            short_hash,
            subject,
            split,
            is_published,
        } => modify_split::render_modify_or_split_commit(
            app,
            modify_split::ModifySplitDialogArgs {
                hash,
                short_hash,
                subject,
                split,
                is_published,
            },
            p,
            cx,
        ),
        ActiveModal::SquashCommits {
            hash,
            short_hash,
            squash_to_head,
            selected_hashes,
        } => squash::render_squash_commits(
            app,
            hash,
            short_hash,
            squash_to_head,
            selected_hashes,
            p,
            cx,
        ),
        ActiveModal::PushUpToCommit {
            hash,
            short_hash,
            force_with_lease,
        } => push_upto::render_push_up_to_commit(app, hash, short_hash, force_with_lease, p, cx),
        ActiveModal::RenameFile { path } => file_ops::render_rename_file(app, path, p, cx),
        ActiveModal::DeleteFileConfirm { paths } => {
            file_ops::render_delete_file_confirm(app, paths, p, cx)
        }
        ActiveModal::EditIgnoreFile { local_exclude } => {
            ignore_stash::render_edit_ignore_file(app, local_exclude, p, cx)
        }
        ActiveModal::RenameStash { selector } => {
            ignore_stash::render_rename_stash(app, selector, p, cx)
        }
        ActiveModal::ScanRepos {
            found,
            selected,
            target_group: _,
        } => scan_repos::render_scan_repos(app, found, selected, p, cx),
        ActiveModal::SelectCommitMessageFromLog => {
            log_select::render_select_commit_message_from_log(app, p, cx)
        }
        ActiveModal::SaveCommitFileAs { hash, path } => {
            save_delete_tag::render_save_commit_file_as(app, hash, path, p, cx)
        }
        ActiveModal::DeleteRemoteTagConfirm { remote, name } => {
            save_delete_tag::render_delete_remote_tag_confirm(app, remote, name, p, cx)
        }
        _ => (String::new(), 440.0, div().into_any_element()),
    }
}
