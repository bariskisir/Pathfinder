use super::common::prelude::*;

#[gpui_kit::test]
fn test_syntax_highlighting_eol_indicator_image_diff_and_all_keyboard_shortcuts(
    cx: &mut TestAppContext,
) {
    let (repo_dir, repo) = create_temp_git_repo();
    // 1. CRLF Rust file edit to verify EOL detection + syntax-highlighted Unified & Split diff
    fs::write(
        repo.root().join("src/main.rs"),
        "pub fn main() {\r\n    let count: usize = 42;\r\n    println!(\"hello\"); // comment\r\n}\r\n",
    )
    .unwrap();

    // 2. Binary PNG image change to verify inline Image Diff Preview
    let icon_bytes = include_bytes!("../../../../build/icon.png");
    fs::write(repo.root().join("logo.png"), icon_bytes).unwrap();
    repo.stage_files(&["logo.png".into()]).unwrap();
    repo.commit(&CommitOptions {
        message: "add logo".into(),
        ..Default::default()
    })
    .unwrap();
    let mut mod_png = icon_bytes.to_vec();
    mod_png.push(0);
    fs::write(repo.root().join("logo.png"), &mod_png).unwrap();

    let settings_dir = TempDir::new().unwrap();
    let settings_path = settings_dir.path().join("settings.json");

    cx.update(|cx| {
        gpui_kit::init(cx);
        pathfinder_app::actions::bind_shortcuts(cx);
    });
    let (app_entity, cx) = cx.add_window_view(|window, cx| {
        let mut settings = AppSettings::default();
        settings.updates.auto_check_on_startup = false;
        PathFinderApp::new(
            settings,
            settings_path,
            Some(repo_dir.path().to_path_buf()),
            window,
            cx,
        )
    });
    cx.run_until_parked();

    // Select Rust file -> verify CRLF detected + syntax-highlighted Unified & Split render cleanly
    app_entity.update(cx, |app, cx| {
        app.select_file("src/main.rs".into(), false, cx);
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    app_entity.read_with(cx, |app, _| {
        assert_eq!(app.active_tab().unwrap().current_file_eol, Some("CRLF"));
    });
    app_entity.update(cx, |app, cx| {
        app.toggle_diff_view_mode(DiffViewMode::Split, cx);
    });
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });

    // Select modified PNG image -> verify inline Image Preview renders cleanly without panic
    app_entity.update(cx, |app, cx| {
        app.select_file("logo.png".into(), false, cx);
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });

    // 3. Focus root & dispatch EVERY newly wired GPUI keyboard shortcut action!
    app_entity.update_in(cx, |app, window, cx| {
        window.focus(&app.focus_handle, cx);
    });
    cx.update(|window, cx| {
        window.dispatch_action(Box::new(ToggleOutputPane), cx);
    });
    assert!(app_entity.read_with(cx, |app, _| app.settings.pane_visibility.output));

    cx.update(|window, cx| {
        window.dispatch_action(Box::new(FocusCommit), cx);
    });
    assert_eq!(
        app_entity.read_with(cx, |app, _| app.modal.clone()),
        ActiveModal::CommitDialog
    );

    cx.update(|window, cx| {
        window.dispatch_action(Box::new(OpenBisect), cx);
    });
    assert_eq!(
        app_entity.read_with(cx, |app, _| app.modal.clone()),
        ActiveModal::BisectDialog
    );

    cx.update(|window, cx| {
        window.dispatch_action(Box::new(OpenGitFlow), cx);
    });
    cx.run_until_parked();
    assert_eq!(
        app_entity.read_with(cx, |app, _| app.modal.clone()),
        ActiveModal::GitFlowConfig
    );

    cx.update(|window, cx| {
        window.dispatch_action(Box::new(OpenSubmodules), cx);
    });
    cx.run_until_parked();
    assert_eq!(
        app_entity.read_with(cx, |app, _| app.modal.clone()),
        ActiveModal::SubmodulesManager
    );

    cx.update(|window, cx| {
        window.dispatch_action(Box::new(OpenWorktrees), cx);
    });
    cx.run_until_parked();
    assert_eq!(
        app_entity.read_with(cx, |app, _| app.modal.clone()),
        ActiveModal::WorktreesManager
    );

    cx.update(|window, cx| {
        window.dispatch_action(Box::new(OpenRepoSettings), cx);
    });
    cx.run_until_parked();
    assert!(app_entity.read_with(cx, |app, _| matches!(
        app.modal,
        ActiveModal::RepoSettings { .. }
    )));

    cx.update(|window, cx| {
        window.dispatch_action(Box::new(CloseModalOrMenu), cx);
    });
    assert_eq!(
        app_entity.read_with(cx, |app, _| app.modal.clone()),
        ActiveModal::None
    );

    cx.update(|window, cx| {
        window.dispatch_action(Box::new(OpenWorkflowPerspective), cx);
    });
    assert_eq!(
        app_entity.read_with(cx, |app, _| app.perspective),
        Perspective::Workflow
    );
    cx.update(|window, cx| {
        window.dispatch_action(Box::new(OpenLogPerspective), cx);
    });
    assert_eq!(
        app_entity.read_with(cx, |app, _| app.perspective),
        Perspective::LogGraph
    );
    cx.update(|window, cx| {
        window.dispatch_action(Box::new(FocusFileFilter), cx);
    });
    assert_eq!(
        app_entity.read_with(cx, |app, _| app.perspective),
        Perspective::WorkingTree
    );
}
