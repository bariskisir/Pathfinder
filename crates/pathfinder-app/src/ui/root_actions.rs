use crate::actions::*;
use crate::state::{ActiveModal, PathFinderApp, PrefsTab};
use gpui_kit::{Context, Div, InteractiveElement, Stateful};
use pathfinder_core::Perspective;

/// Attaches repository, local, remote, branch, and workflow action handlers to the workspace root.
pub(super) fn wire_workspace_actions(
    root: Stateful<Div>,
    cx: &mut Context<PathFinderApp>,
) -> Stateful<Div> {
    root.on_action(cx.listener(|this, _: &OpenRepo, _, cx| this.open_repository_picker(cx)))
        .on_action(cx.listener(|this, _: &CloneRepo, w, cx| {
            this.open_clone_wizard(w, cx);
        }))
        .on_action(cx.listener(|this, _: &InitRepo, w, cx| {
            this.open_modal_with_defaults(
                ActiveModal::InitRepo,
                ("Folder", ""),
                ("Branch", "main"),
                ("", ""),
                w,
                cx,
            );
        }))
        .on_action(cx.listener(|this, _: &RefreshRepo, _, cx| this.refresh_active_repo(cx)))
        .on_action(cx.listener(|this, _: &CloseTab, _, cx| {
            let idx = this.active_tab_idx;
            this.close_tab(idx, cx);
        }))
        .on_action(cx.listener(|this, _: &OpenPreferences, w, cx| {
            this.open_preferences_modal(PrefsTab::Appearance, w, cx);
        }))
        .on_action(cx.listener(|this, _: &OpenRepoSettings, w, cx| {
            this.open_repo_settings_modal(w, cx);
        }))
        .on_action(cx.listener(|this, _: &StageSelected, _, cx| this.stage_selected_files(cx)))
        .on_action(cx.listener(|this, _: &UnstageSelected, _, cx| this.unstage_selected_files(cx)))
        .on_action(cx.listener(|this, _: &StageAll, _, cx| this.stage_all(cx)))
        .on_action(cx.listener(|this, _: &UnstageAll, _, cx| this.unstage_all(cx)))
        .on_action(
            cx.listener(|this, _: &DiscardSelected, _, cx| this.confirm_discard_selected(cx)),
        )
        .on_action(cx.listener(|this, _: &OpenSaveStash, w, cx| {
            this.open_modal_with_defaults(
                ActiveModal::SaveStash {
                    include_untracked: true,
                    keep_index: false,
                    selected_only: false,
                },
                ("Message", ""),
                ("", ""),
                ("", ""),
                w,
                cx,
            );
        }))
        .on_action(cx.listener(|this, _: &OpenIgnoreDialog, w, cx| {
            let def = this
                .active_tab()
                .and_then(|t| t.selected_files.first().cloned())
                .unwrap_or_default();
            this.open_modal_with_defaults(
                ActiveModal::AddIgnoreRule {
                    local_exclude: false,
                },
                ("Pattern", &def),
                ("", ""),
                ("", ""),
                w,
                cx,
            );
        }))
        .on_action(cx.listener(|this, _: &FetchAll, _, cx| this.fetch_all(cx)))
        .on_action(cx.listener(|this, _: &PullDefault, _, cx| this.pull_default(None, cx)))
        .on_action(cx.listener(|this, _: &PushDefault, _, cx| this.request_push_default(cx)))
        .on_action(cx.listener(|this, _: &SyncRepo, _, cx| this.sync_repo(cx)))
        .on_action(cx.listener(|this, _: &OpenCreateBranch, w, cx| {
            this.shortcut_add_branch(w, cx);
        }))
        .on_action(cx.listener(|this, _: &OpenCheckoutDialog, w, cx| {
            this.open_modal_with_defaults(
                ActiveModal::CheckoutRef,
                ("Ref", ""),
                ("", ""),
                ("", ""),
                w,
                cx,
            );
        }))
        .on_action(cx.listener(|this, _: &OpenMergeDialog, w, cx| {
            this.shortcut_open_merge(w, cx);
        }))
        .on_action(cx.listener(|this, _: &CherryPickSelectedCommit, _, cx| {
            this.shortcut_cherry_pick_selected(cx);
        }))
        .on_action(cx.listener(|this, _: &RevertSelectedCommit, _, cx| {
            this.shortcut_revert_selected(cx);
        }))
        .on_action(cx.listener(|this, _: &OpenRebaseDialog, w, cx| {
            this.shortcut_open_rebase(w, cx);
        }))
        .on_action(cx.listener(|this, _: &SquashSelectedCommits, w, cx| {
            this.shortcut_squash_selected(w, cx);
        }))
        .on_action(cx.listener(|this, _: &RenameOrEditSelected, w, cx| {
            this.shortcut_rename_or_edit_selected(w, cx);
        }))
        .on_action(cx.listener(|this, _: &ResetSelectedCommit, _, cx| {
            this.shortcut_reset_selected(cx);
        }))
        .on_action(cx.listener(|this, _: &ResetAdvancedSelectedCommit, w, cx| {
            this.shortcut_reset_advanced_selected(w, cx);
        }))
        .on_action(cx.listener(|this, _: &UseCommitMessageForCommit, w, cx| {
            this.shortcut_use_commit_message(w, cx);
        }))
        .on_action(cx.listener(|this, _: &FocusCommit, _, cx| {
            this.open_commit_dialog(cx);
        }))
        .on_action(cx.listener(|this, _: &FocusFileFilter, w, cx| {
            if !matches!(
                this.perspective,
                Perspective::WorkingTree | Perspective::Review
            ) {
                this.set_perspective(Perspective::WorkingTree, cx);
            }
            this.file_filter_input.update(cx, |s, cx| s.focus(w, cx));
        }))
        .on_action(cx.listener(|this, _: &OpenInteractiveRebase, _, cx| {
            let base = this.default_interactive_rebase_base();
            this.open_interactive_rebase(base, cx);
        }))
        .on_action(cx.listener(|this, _: &OpenBisect, w, cx| {
            this.open_modal_with_defaults(
                ActiveModal::BisectDialog,
                ("Bad", "HEAD"),
                ("Good", ""),
                ("", ""),
                w,
                cx,
            );
        }))
        .on_action(cx.listener(|this, _: &OpenGitFlow, w, cx| {
            this.open_git_flow_config_modal(w, cx);
        }))
        .on_action(cx.listener(|this, _: &OpenSubmodules, w, cx| {
            this.open_submodules_modal(w, cx);
        }))
        .on_action(cx.listener(|this, _: &OpenWorktrees, w, cx| {
            this.open_worktrees_modal(w, cx);
        }))
        .on_action(cx.listener(|this, _: &RebaseToHead, w, cx| {
            let br = this
                .active_tab()
                .and_then(|t| {
                    t.selected_branch
                        .clone()
                        .or_else(|| t.status.branch.head_name.clone())
                })
                .unwrap_or_default();
            this.open_modal_with_defaults(
                ActiveModal::RebaseToHead { autostash: true },
                ("Branch", &br),
                ("", ""),
                ("", ""),
                w,
                cx,
            );
        }))
        .on_action(cx.listener(|this, _: &RebaseStep, _, cx| {
            this.rebase_step_async(cx);
        }))
        .on_action(cx.listener(|this, _: &ToggleExecutableBit, _, cx| {
            this.set_executable_flag_selected(true, cx);
        }))
        .on_action(cx.listener(|this, _: &FetchMore, w, cx| {
            this.open_fetch_more_modal(None, w, cx);
        }))
}
