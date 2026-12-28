mod hooks;
mod lfs;
mod lfs_actions;
mod notes;
mod rerere;
mod sparse;
mod submodules;
mod subtree;
mod worktrees;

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
        ActiveModal::SubmodulesManager => submodules::render_submodules_manager(app, p, cx),
        ActiveModal::SubtreeManager { squash } => subtree::render_subtree_manager(app, squash, p, cx),
        ActiveModal::WorktreeDialog { action, loading, .. } => {
            worktrees::selection::render(app, action, loading, p, cx)
        }
        ActiveModal::WorktreesManager => worktrees::render_worktrees_manager(app, p, cx),
        ActiveModal::LfsManager { status, locks } => lfs::render_lfs_manager(app, status, locks, p, cx),
        ActiveModal::NotesManager { namespace, notes } => {
            notes::render_notes_manager(app, namespace, notes, p, cx)
        }
        ActiveModal::SparseCheckoutManager { info, cone } => {
            sparse::render_sparse_checkout_manager(app, info, cone, p, cx)
        }
        ActiveModal::RerereManager { status, diff_preview } => {
            rerere::render_rerere_manager(app, status, diff_preview, p, cx)
        }
        ActiveModal::HooksManager { hooks } => hooks::render_hooks_manager(app, hooks, p, cx),
        _ => unreachable!(),
    }
}
