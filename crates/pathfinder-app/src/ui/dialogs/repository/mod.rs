mod clone_footer;
mod clone_step_dir;
mod clone_step_repo;
mod clone_step_selection;
mod clone_wizard;
mod depth_case;
mod fetch_more;
mod init_history;
mod push_to;
mod remotes;
mod remotes_actions;
mod remotes_list;
mod repo_groups;
mod repo_settings;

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
        ActiveModal::CloneRepo(state) => clone_wizard::render_clone_repo(app, state, p, cx),
        ActiveModal::InitRepo => init_history::render_init_repo(app, p, cx),
        ActiveModal::RenameRepo { path } => init_history::render_rename_repo(app, path, p, cx),
        ActiveModal::RepoGroupsManager => repo_groups::render_repo_groups_manager(app, p, cx),
        ActiveModal::ManageRemotes {
            editing_remote,
            fetch_after_add,
            test_status,
        } => {
            remotes::render_manage_remotes(app, editing_remote, fetch_after_add, test_status, p, cx)
        }
        ActiveModal::RenameRemote { old_name } => {
            remotes::render_rename_remote(app, old_name, p, cx)
        }
        ActiveModal::PushTo {
            force_with_lease,
            force,
            push_tags,
        } => push_to::render_push_to(app, force_with_lease, force, push_tags, p, cx),
        ActiveModal::RepoSettings { entries } => {
            repo_settings::render_repo_settings(app, entries, p, cx)
        }
        ActiveModal::CommitMessageHistory => {
            init_history::render_commit_message_history(app, p, cx)
        }
        ActiveModal::SetShallowDepth => depth_case::render_set_depth(app, p, cx),
        ActiveModal::FetchMore { remote, is_shallow } => {
            fetch_more::render_fetch_more(app, remote, is_shallow, p, cx)
        }
        ActiveModal::FixCaseChange { path } => depth_case::render_fix_case(app, &path, p, cx),
        _ => unreachable!(),
    }
}
