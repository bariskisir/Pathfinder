mod bisect_archive;
mod bundle;
mod clean_compare;
mod discard_ignore;
mod patch;
mod stash;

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
        ActiveModal::SaveStash {
            include_untracked,
            keep_index,
            selected_only,
        } => stash::render_save_stash(app, include_untracked, keep_index, selected_only, p, cx),
        ActiveModal::DiscardConfirm { paths } => {
            discard_ignore::render_discard_confirm(app, paths, p, cx)
        }
        ActiveModal::CleanWorkingTree {
            include_dirs,
            include_ignored,
            preview,
        } => clean_compare::render_clean_working_tree(
            app,
            include_dirs,
            include_ignored,
            preview,
            p,
            cx,
        ),
        ActiveModal::AddIgnoreRule { local_exclude } => {
            discard_ignore::render_add_ignore_rule(app, local_exclude, p, cx)
        }
        ActiveModal::PatchDialog => patch::render_patch_dialog(app, p, cx),
        ActiveModal::CreateArchive => bisect_archive::render_create_archive(app, p, cx),
        ActiveModal::BundleDialog => bundle::render_bundle_dialog(app, p, cx),
        ActiveModal::CompareRefs => clean_compare::render_compare_refs(app, p, cx),
        ActiveModal::BisectDialog => bisect_archive::render_bisect_dialog(app, p, cx),
        _ => unreachable!(),
    }
}
