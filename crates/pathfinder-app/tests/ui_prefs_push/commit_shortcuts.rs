use super::helpers::{draw, init_app};
use gpui_kit::TestAppContext;
use pathfinder_app::actions::{
    CherryPickSelectedCommit, CloseModalOrMenu, OpenAddTag, OpenCreateBranch, OpenRebaseDialog,
    RenameOrEditSelected, ResetAdvancedSelectedCommit, ResetSelectedCommit, RevertSelectedCommit,
    SquashSelectedCommits, UseCommitMessageForCommit,
};
use pathfinder_app::state::{ActiveModal, FocusedPane};
use pathfinder_git::{CommitOptions, GitRepository, SystemGitRunner};
use pretty_assertions::assert_eq;
use std::fs;

#[gpui_kit::test]
fn test_commit_context_shortcuts_f2_edit_message_and_commit_actions(cx: &mut TestAppContext) {
    let repo_dir = tempfile::tempdir().unwrap();
    let repo =
        GitRepository::init(repo_dir.path(), Some("main"), SystemGitRunner::default()).unwrap();
    repo.config_set_local("user.name", "Test User").unwrap();
    repo.config_set_local("user.email", "test@example.com")
        .unwrap();
    fs::write(repo.root().join("a.txt"), "one\n").unwrap();
    repo.stage_all().unwrap();
    repo.commit(&CommitOptions {
        message: "initial commit".into(),
        ..Default::default()
    })
    .unwrap();
    fs::write(repo.root().join("a.txt"), "two\n").unwrap();
    repo.stage_all().unwrap();
    repo.commit(&CommitOptions {
        message: "second commit subject".into(),
        ..Default::default()
    })
    .unwrap();

    let (_sdir, _sp, app, vcx) = init_app(cx, Some(repo_dir.path().to_path_buf()), false);
    draw(vcx);

    let head_hash = app.read_with(vcx, |a, _| {
        let tab = a.active_tab().expect("active tab");
        tab.journal
            .first()
            .expect("journal has commits")
            .commit
            .hash
            .clone()
    });

    // Focus Journal and select HEAD commit.
    app.update_in(vcx, |a, w, cx| {
        a.focus_pane(FocusedPane::Journal, w, cx);
        a.select_commit_single(head_hash.clone(), cx);
    });
    vcx.run_until_parked();
    draw(vcx);

    // F2 -> opens Edit Commit Message modal populated with the full commit message.
    vcx.update(|w, cx| w.dispatch_action(Box::new(RenameOrEditSelected), cx));
    vcx.run_until_parked();
    app.read_with(vcx, |a, cx| {
        assert!(matches!(
            &a.modal,
            ActiveModal::EditCommitMessage { hash, .. } if hash == &head_hash
        ));
        assert!(
            a.code_editor_input
                .read(cx)
                .value()
                .contains("second commit subject")
        );
    });

    vcx.update(|w, cx| w.dispatch_action(Box::new(CloseModalOrMenu), cx));

    // Ctrl+Shift+M -> Cherry-Pick modal for selected commit.
    vcx.update(|w, cx| w.dispatch_action(Box::new(CherryPickSelectedCommit), cx));
    app.read_with(vcx, |a, _| {
        assert!(matches!(
            &a.modal,
            ActiveModal::CherryPickOptions { hash, .. } if hash == &head_hash
        ));
    });
    vcx.update(|w, cx| w.dispatch_action(Box::new(CloseModalOrMenu), cx));

    // Ctrl+Alt+M -> Revert modal for selected commit.
    vcx.update(|w, cx| w.dispatch_action(Box::new(RevertSelectedCommit), cx));
    app.read_with(vcx, |a, _| {
        assert!(matches!(
            &a.modal,
            ActiveModal::RevertOptions { hash, .. } if hash == &head_hash
        ));
    });
    vcx.update(|w, cx| w.dispatch_action(Box::new(CloseModalOrMenu), cx));

    // Ctrl+D -> Rebase modal.
    vcx.update(|w, cx| w.dispatch_action(Box::new(OpenRebaseDialog), cx));
    app.read_with(vcx, |a, _| {
        assert!(matches!(a.modal, ActiveModal::RebaseBranch { .. }));
    });
    vcx.update(|w, cx| w.dispatch_action(Box::new(CloseModalOrMenu), cx));

    // Ctrl+J -> Squash modal.
    vcx.update(|w, cx| w.dispatch_action(Box::new(SquashSelectedCommits), cx));
    vcx.run_until_parked();
    app.read_with(vcx, |a, _| {
        assert!(matches!(a.modal, ActiveModal::SquashCommits { .. }));
    });
    vcx.update(|w, cx| w.dispatch_action(Box::new(CloseModalOrMenu), cx));

    // F7 -> Create Branch pre-filled with selected commit hash.
    vcx.update(|w, cx| w.dispatch_action(Box::new(OpenCreateBranch), cx));
    app.read_with(vcx, |a, cx| {
        assert_eq!(a.modal, ActiveModal::CreateBranch);
        assert_eq!(a.modal_input_2.read(cx).value(), head_hash);
    });
    vcx.update(|w, cx| w.dispatch_action(Box::new(CloseModalOrMenu), cx));

    // Shift+F7 -> Create Tag targeting selected commit hash.
    vcx.update(|w, cx| w.dispatch_action(Box::new(OpenAddTag), cx));
    app.read_with(vcx, |a, cx| {
        assert!(matches!(
            &a.modal,
            ActiveModal::CreateTag { target: Some(t), .. } if t == &head_hash
        ));
        assert_eq!(a.modal_input_3.read(cx).value(), head_hash);
    });
    vcx.update(|w, cx| w.dispatch_action(Box::new(CloseModalOrMenu), cx));

    // Ctrl+R -> Reset confirmation for selected commit.
    vcx.update(|w, cx| w.dispatch_action(Box::new(ResetSelectedCommit), cx));
    app.read_with(vcx, |a, _| {
        assert!(matches!(
            &a.modal,
            ActiveModal::ResetConfirm { hash, .. } if hash == &head_hash
        ));
    });
    vcx.update(|w, cx| w.dispatch_action(Box::new(CloseModalOrMenu), cx));

    // Ctrl+Shift+R -> Reset Advanced targeting selected commit.
    vcx.update(|w, cx| w.dispatch_action(Box::new(ResetAdvancedSelectedCommit), cx));
    app.read_with(vcx, |a, _| {
        assert!(matches!(
            &a.modal,
            ActiveModal::ResetToRef { target, .. } if target == &head_hash
        ));
    });
    vcx.update(|w, cx| w.dispatch_action(Box::new(CloseModalOrMenu), cx));

    // Ctrl+Shift+K -> Use Message for Commit loads subject and opens Commit Dialog.
    vcx.update(|w, cx| w.dispatch_action(Box::new(UseCommitMessageForCommit), cx));
    app.read_with(vcx, |a, cx| {
        assert_eq!(a.modal, ActiveModal::CommitDialog);
        assert_eq!(
            a.commit_message_input.read(cx).value(),
            "second commit subject"
        );
    });
}
