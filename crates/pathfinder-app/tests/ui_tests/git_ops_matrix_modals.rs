use super::common::prelude::*;

pub fn verify_context_menus_and_modals(
    app_entity: &Entity<PathFinderApp>,
    side_sha: &str,
    cx: &mut VisualTestContext,
) {
    // 7. Render ALL context menu target variants without panic
    for target in [
        ContextMenuTarget::RepoGroup {
            name: "Repositories".into(),
            expanded: true,
        },
        ContextMenuTarget::Directory {
            rel_path: "src".into(),
            name: "src".into(),
        },
        ContextMenuTarget::LocalBranch {
            name: "side".into(),
            is_current: false,
        },
        ContextMenuTarget::RemoteBranch {
            name: "origin/main".into(),
        },
        ContextMenuTarget::Tag {
            name: "v0.1.0".into(),
        },
        ContextMenuTarget::Stash {
            selector: "stash@{0}".into(),
            message: "wip".into(),
        },
    ] {
        app_entity.update(cx, |app, cx| {
            app.open_context_menu(target, point(px(140.0), px(160.0)), cx);
        });
        cx.update(|window, cx| {
            window.draw(cx).clear(cx);
        });
    }
    app_entity.update(cx, pathfinder_app::state::PathFinderApp::close_context_menu);

    // 8. Render ALL major modals across the app to verify zero panics
    let modals = vec![
        ActiveModal::CloneRepo(CloneWizardState::default()),
        ActiveModal::InitRepo,
        ActiveModal::RepoGroupsManager,
        ActiveModal::PullOptions {
            mode: PullMode::Rebase,
            autostash: true,
            prune: true,
        },
        ActiveModal::FetchOptions {
            all_remotes: true,
            prune: true,
            tags: true,
        },
        ActiveModal::CommitDialog,
        ActiveModal::CreateBranch,
        ActiveModal::CheckoutRef,
        ActiveModal::RenameBranch {
            old_name: "side".into(),
        },
        ActiveModal::DeleteBranchConfirm {
            name: "side".into(),
            is_remote: false,
            force: true,
        },
        ActiveModal::DeleteTagConfirm {
            name: "v0.1.0".into(),
        },
        ActiveModal::DropStashConfirm {
            selector: "stash@{0}".into(),
            message: "wip".into(),
        },
        ActiveModal::StashBranch {
            selector: "stash@{0}".into(),
        },
        ActiveModal::CherryPickOptions {
            hash: side_sha.to_string(),
            subject: "side commit".into(),
            no_commit: false,
            append_sha: true,
        },
        ActiveModal::RevertOptions {
            hash: side_sha.to_string(),
            subject: "side commit".into(),
            no_commit: false,
            mainline: 1,
            parent_hashes: Vec::new(),
        },
        ActiveModal::SetUpstream {
            branch: "main".into(),
        },
        ActiveModal::MergeBranch {
            mode: MergeMode::NoFastForward,
            no_commit: false,
        },
        ActiveModal::RebaseBranch {
            autostash: true,
            rebase_merges: false,
        },
        ActiveModal::ResetToRef {
            target: "HEAD".into(),
            mode: ResetMode::Mixed,
        },
        ActiveModal::CreateTag {
            target: None,
            annotated: true,
            gpg_sign: false,
        },
        ActiveModal::SaveStash {
            include_untracked: true,
            keep_index: false,
            selected_only: false,
        },
        ActiveModal::PushTo {
            force_with_lease: true,
            force: false,
            push_tags: false,
        },
        ActiveModal::GitFlowConfig,
        ActiveModal::GitFlowAction(GitFlowActionKind::StartHotfix),
        ActiveModal::GitFlowAction(GitFlowActionKind::FinishHotfix),
        ActiveModal::SubmodulesManager,
        ActiveModal::SubtreeManager { squash: true },
        ActiveModal::WorktreesManager,
        ActiveModal::BundleDialog,
        ActiveModal::BisectDialog,
        ActiveModal::CompareRefs,
        ActiveModal::PatchDialog,
        ActiveModal::CreateArchive,
        ActiveModal::AddIgnoreRule {
            local_exclude: false,
        },
        ActiveModal::RepoSettings {
            entries: Vec::new(),
        },
        ActiveModal::CommitMessageHistory,
        ActiveModal::UpdaterDialog,
        ActiveModal::DiagnosticsDialog,
        ActiveModal::AboutDialog,
    ];
    for m in modals {
        app_entity.update(cx, |app, cx| {
            app.modal = m;
            cx.notify();
        });
        cx.update(|window, cx| {
            window.draw(cx).clear(cx);
        });
    }

    // 9. Force-deleting an unpushed/unmerged local branch (`side`) succeeds without error.
    app_entity.update(cx, |app, cx| {
        app.modal = ActiveModal::None;
        app.toast = None;
        app.delete_branch("side", true, cx);
    });
    cx.run_until_parked();
    app_entity.read_with(cx, |app, _| {
        assert!(
            !app.active_tab()
                .unwrap()
                .branches
                .iter()
                .any(|b| !b.is_remote && b.name == "side"),
            "unpushed/unmerged local branch `side` should be deleted cleanly"
        );
        assert!(
            !app.toast
                .as_ref()
                .is_some_and(|t| t.kind == ToastKind::Error),
            "deleting unpushed branch must not produce an error toast: {:?}",
            app.toast
        );
    });
}
