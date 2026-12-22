//! Modal dialog dispatcher organized cleanly by workflow domain.

mod advanced;
mod branch;
mod force_push_dialog;
mod git_missing;
mod history;
mod info;
mod local;
mod message_dialog;
mod modal_overlay;
mod preferences;
mod quick_find;
mod repository;
mod review_configure;
mod ssh_host_dialog;
mod toolbar_config;
mod tools_dialogs;
mod updater;
pub(crate) mod user_git_config;
mod workflow;

use crate::state::ActiveModal;
use crate::state::PathFinderApp;
use gpui_kit::Context;
use gpui_kit::IntoElement;
use gpui_kit::Window;

/// Renders Commit Details or Stash Details body inside a detached secondary OS window.
pub(crate) fn render_detached_inspector_body(
    app: &mut PathFinderApp,
    modal_kind: ActiveModal,
    p: &pathfinder_core::PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    workflow::render(app, modal_kind, p, cx)
}

/// Renders the active modal dialog by dispatching to its dedicated domain module.
pub fn render_active_modal(
    app: &mut PathFinderApp,
    window: &mut Window,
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
            880.0,
            preferences::render(app, tab, window, &p, cx).into_any_element(),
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
        | ActiveModal::ClearStashesConfirm
        | ActiveModal::PushConfirm { .. }
        | ActiveModal::ResetConfirm { .. }
        | ActiveModal::UndoLastCommitConfirm { .. }
        | ActiveModal::AbortOperationConfirm { .. }
        | ActiveModal::ExitConfirm
        | ActiveModal::StashBranch { .. }
        | ActiveModal::CherryPickOptions { .. }
        | ActiveModal::RevertOptions { .. }
        | ActiveModal::CommitInspector { .. }
        | ActiveModal::StashInspector { .. }
        | ActiveModal::RebaseReword { .. } => workflow::render(app, modal_kind, &p, cx),

        ActiveModal::CloneRepo(_)
        | ActiveModal::InitRepo
        | ActiveModal::RenameRepo { .. }
        | ActiveModal::RepoGroupsManager
        | ActiveModal::ManageRemotes { .. }
        | ActiveModal::RenameRemote { .. }
        | ActiveModal::PushTo { .. }
        | ActiveModal::RepoSettings { .. }
        | ActiveModal::CommitMessageHistory
        | ActiveModal::SetShallowDepth
        | ActiveModal::FetchMore { .. }
        | ActiveModal::FixCaseChange { .. } => repository::render(app, modal_kind, &p, cx),

        ActiveModal::CreateBranch
        | ActiveModal::CheckoutRef
        | ActiveModal::RenameBranch { .. }
        | ActiveModal::SetUpstream { .. }
        | ActiveModal::MergeBranch { .. }
        | ActiveModal::RebaseBranch { .. }
        | ActiveModal::RebaseToHead { .. }
        | ActiveModal::ResetToRef { .. }
        | ActiveModal::CreateTag { .. }
        | ActiveModal::GitFlowConfig
        | ActiveModal::GitFlowAction(_) => branch::render(app, modal_kind, &p, cx),

        ActiveModal::SaveStash { .. }
        | ActiveModal::DiscardConfirm { .. }
        | ActiveModal::CleanWorkingTree { .. }
        | ActiveModal::AddIgnoreRule { .. }
        | ActiveModal::PatchDialog
        | ActiveModal::CreateArchive
        | ActiveModal::BundleDialog
        | ActiveModal::CompareRefs
        | ActiveModal::BisectDialog => local::render(app, modal_kind, &p, cx),

        ActiveModal::SubmodulesManager
        | ActiveModal::SubtreeManager { .. }
        | ActiveModal::WorktreesManager
        | ActiveModal::LfsManager { .. }
        | ActiveModal::NotesManager { .. }
        | ActiveModal::SparseCheckoutManager { .. }
        | ActiveModal::RerereManager { .. }
        | ActiveModal::HooksManager { .. } => advanced::render(app, modal_kind, &p, cx),

        ActiveModal::EditCommitMessage { .. }
        | ActiveModal::EditCommitAuthor { .. }
        | ActiveModal::ModifyOrSplitCommit { .. }
        | ActiveModal::SquashCommits { .. }
        | ActiveModal::PushUpToCommit { .. }
        | ActiveModal::RenameFile { .. }
        | ActiveModal::DeleteFileConfirm { .. }
        | ActiveModal::EditIgnoreFile { .. }
        | ActiveModal::RenameStash { .. }
        | ActiveModal::ScanRepos { .. }
        | ActiveModal::SelectCommitMessageFromLog
        | ActiveModal::SaveCommitFileAs { .. }
        | ActiveModal::DeleteRemoteTagConfirm { .. } => history::render(app, modal_kind, &p, cx),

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
        ActiveModal::SshHostVerify(prompt) => ssh_host_dialog::render(app, prompt, &p, cx),
        ActiveModal::MessageDialog { kind, message } => {
            message_dialog::render(app, kind, message, &p, cx)
        }

        ActiveModal::CommandPalette | ActiveModal::FindObject { .. } => {
            quick_find::render(app, modal_kind, &p, cx)
        }
        ActiveModal::ConfigureToolbar => toolbar_config::render(app, &p, cx),
        ActiveModal::UserGitConfig { entries } => {
            user_git_config::render_modal(app, &entries, &p, cx)
        }

        ActiveModal::DiagnosticsDialog | ActiveModal::AboutDialog => {
            info::render(app, modal_kind, &p, cx)
        }
        ActiveModal::ToolOutput { title, content } => {
            tools_dialogs::render_tool_output(app, title, content, &p, cx)
        }
        ActiveModal::GarbageCollection {
            aggressive,
            prune_now,
        } => tools_dialogs::render_garbage_collection(app, aggressive, prune_now, &p, cx),
        ActiveModal::ReviewConfigure {
            provider,
            host,
            has_saved_token,
        } => {
            review_configure::render_review_configure(app, provider, host, has_saved_token, &p, cx)
        }
    };

    Some(modal_overlay::wrap_modal(
        app, title, width, body, window, &p, cx,
    ))
}
