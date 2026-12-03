mod command_list;
mod command_list_branch;
mod command_list_git;
mod command_palette;
mod depth_case;
mod find_object;
mod toolbar_cfg;
mod user_git_config;
mod user_git_config_body;
mod user_git_config_extra;

pub use user_git_config::render_global_config_panel;

use crate::state::{ActiveModal, PathFinderApp};
use gpui_kit::{AnyElement, Context, IntoElement};
use pathfinder_core::PathFinderPalette;

pub(super) fn render(
    app: &mut PathFinderApp,
    modal: ActiveModal,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, AnyElement) {
    match modal {
        ActiveModal::CommandPalette => command_palette::render(app, p, cx),
        ActiveModal::FindObject { tracked_files } => {
            find_object::render(app, &tracked_files, p, cx)
        }
        ActiveModal::ConfigureToolbar => toolbar_cfg::render_configure_toolbar(app, p, cx),
        ActiveModal::SetShallowDepth => depth_case::render_set_depth(app, p, cx),
        ActiveModal::FixCaseChange { path } => depth_case::render_fix_case(app, &path, p, cx),
        ActiveModal::UserGitConfig { entries } => {
            user_git_config::render_modal(app, &entries, p, cx)
        }
        _ => (String::new(), 420.0, gpui_kit::div().into_any_element()),
    }
}
