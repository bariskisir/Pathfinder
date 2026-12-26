mod action_catalog;
mod action_catalog_branch;
mod action_catalog_git;
mod actions_tab;
mod objects_tab;

pub(crate) use actions_tab::filtered_palette_commands;
pub(crate) use objects_tab::filtered_object_hits;

use crate::foundation::PathFinderPalette;
use crate::state::ActiveModal;
use crate::state::PathFinderApp;
use gpui_kit::AnyElement;
use gpui_kit::Context;
use gpui_kit::IntoElement;

pub(crate) fn render(
    app: &mut PathFinderApp,
    modal: ActiveModal,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, AnyElement) {
    match modal {
        ActiveModal::CommandPalette => actions_tab::render(app, p, cx),
        ActiveModal::FindObject { tracked_files } => objects_tab::render(app, &tracked_files, p, cx),
        _ => (String::new(), 420.0, gpui_kit::div().into_any_element()),
    }
}
