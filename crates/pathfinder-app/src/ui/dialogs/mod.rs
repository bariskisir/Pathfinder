mod advanced_dialogs;
mod branch_dialogs;
mod force_push_dialog;
mod git_missing;
mod history_file_dialogs;
mod info_dialogs;
mod local_dialogs;
mod message_dialog;
mod modal_overlay;
pub(crate) mod palette_dialogs;
mod preferences;
mod repo_dialogs;
mod updater;
mod workflow_popups;

use crate::state::{ActiveModal, PathFinderApp};
use gpui_kit::{Context, IntoElement, Window};

/// Renders Commit Details or Stash Details body inside a detached secondary OS window.
pub(crate) fn render_detached_inspector_body(
    app: &mut PathFinderApp,
    modal_kind: ActiveModal,
    p: &pathfinder_core::PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    workflow_popups::render(app, modal_kind, p, cx)
}

/// Renders the active modal dialog by dispatching to its dedicated domain module.
pub fn render_active_modal(
    app: &mut PathFinderApp,
    _window: &mut Window,
    cx: &mut Context<PathFinderApp>,
) -> Option<impl IntoElement + use<>> {
    if app.modal == ActiveModal::None
        || (app.detail_windows.enabled && app.has_detached_inspector_modal())
    {
        return None;
    }

    let modal_kind = app.modal.clone();
    let p = app.palette.clone();

    let (title, width, body): (String, f32, gpui_kit::AnyElement) = match modal_kind {
        ActiveModal::None => return None,
        ActiveModal::GitMissing => git_missing::render(app, &p, cx),
        ActiveModal::Preferences(tab) => (
            app.t("prefs.title").to_string(),
            800.0,
            preferences::render(app, tab, &p, cx).into_any_element(),
        ),
        ActiveModal::UpdaterDialog => {
            let repo_slug = format!(
                "{}/{}",
                app.settings.updates.repo_owner, app.settings.updates.repo_name
            );
            (
                app.tf("dialog.updater_title", &[("repo", &repo_slug)]),
                560.0,
                updater::render(app, &p, cx).into_any_element(),
            )
        }
        ActiveModal::PullOptions { .. }
        | ActiveModal::FetchOptions { .. }
        | ActiveModal::CommitDialog
        | ActiveModal::DeleteBranchConfirm { .. }
        | ActiveModal::DeleteTagConfirm { .. }
        | ActiveModal::DropStashConfirm { .. }
        | ActiveModal::StashBranch { .. }
        | ActiveModal::CherryPickOptions { .. }
        | ActiveModal::RevertOptions { .. }
        | ActiveModal::CommitInspector { .. }
        | ActiveModal::StashInspector { .. }
        | ActiveModal::RebaseReword { .. } => workflow_popups::render(app, modal_kind, &p, cx),

        ActiveModal::CloneRepo(_)
        | ActiveModal::InitRepo
        | ActiveModal::RepoGroupsManager
        | ActiveModal::ManageRemotes { .. }
        | ActiveModal::PushTo { .. }
        | ActiveModal::RepoSettings { .. }
        | ActiveModal::CommitMessageHistory => repo_dialogs::render(app, modal_kind, &p, cx),

        ActiveModal::CreateBranch
        | ActiveModal::CheckoutRef
        | ActiveModal::RenameBranch { .. }
        | ActiveModal::SetUpstream { .. }
        | ActiveModal::MergeBranch { .. }
        | ActiveModal::RebaseBranch { .. }
        | ActiveModal::ResetToRef { .. }
        | ActiveModal::CreateTag { .. }
        | ActiveModal::GitFlowConfig
        | ActiveModal::GitFlowAction(_) => branch_dialogs::render(app, modal_kind, &p, cx),

        ActiveModal::SaveStash { .. }
        | ActiveModal::DiscardConfirm { .. }
        | ActiveModal::CleanWorkingTree { .. }
        | ActiveModal::AddIgnoreRule { .. }
        | ActiveModal::PatchDialog
        | ActiveModal::CreateArchive
        | ActiveModal::BundleDialog
        | ActiveModal::CompareRefs
        | ActiveModal::BisectDialog => local_dialogs::render(app, modal_kind, &p, cx),

        ActiveModal::SubmodulesManager
        | ActiveModal::SubtreeManager { .. }
        | ActiveModal::WorktreesManager
        | ActiveModal::LfsManager { .. }
        | ActiveModal::NotesManager { .. }
        | ActiveModal::SparseCheckoutManager { .. }
        | ActiveModal::RerereManager { .. }
        | ActiveModal::HooksManager { .. } => advanced_dialogs::render(app, modal_kind, &p, cx),

        ActiveModal::EditCommitMessage { .. }
        | ActiveModal::EditCommitAuthor { .. }
        | ActiveModal::SquashCommits { .. }
        | ActiveModal::PushUpToCommit { .. }
        | ActiveModal::RenameFile { .. }
        | ActiveModal::DeleteFileConfirm { .. }
        | ActiveModal::EditIgnoreFile { .. }
        | ActiveModal::RenameStash { .. }
        | ActiveModal::ScanRepos { .. }
        | ActiveModal::SelectCommitMessageFromLog
        | ActiveModal::SaveCommitFileAs { .. }
        | ActiveModal::DeleteRemoteTagConfirm { .. } => {
            history_file_dialogs::render(app, modal_kind, &p, cx)
        }

        ActiveModal::ForcePushConfirm {
            branch,
            remote,
            refspec,
            set_upstream,
            push_tags,
            details,
        } => force_push_dialog::render(
            app,
            branch,
            remote,
            refspec,
            set_upstream,
            push_tags,
            details,
            &p,
            cx,
        ),
        ActiveModal::MessageDialog { kind, message } => {
            message_dialog::render(app, kind, message, &p, cx)
        }

        ActiveModal::CommandPalette
        | ActiveModal::FindObject { .. }
        | ActiveModal::ConfigureToolbar
        | ActiveModal::SetShallowDepth
        | ActiveModal::FixCaseChange { .. }
        | ActiveModal::UserGitConfig { .. } => palette_dialogs::render(app, modal_kind, &p, cx),

        ActiveModal::DiagnosticsDialog | ActiveModal::AboutDialog => {
            info_dialogs::render(app, modal_kind, &p, cx)
        }
    };

    Some(modal_overlay::wrap_modal(app, title, width, body, &p, cx))
}
