use super::common::prelude::*;

#[gpui_kit::test]
fn test_history_editing_file_ops_scan_repos_and_log_filters_e2e_ui(cx: &mut TestAppContext) {
    let (repo_dir, repo) = create_temp_git_repo();
    let (repo_dir_2, _repo2) = create_temp_git_repo();
    let bare = TempDir::new().unwrap();
    repo.runner()
        .run(&GitCommandSpec::new(bare.path(), ["init", "--bare"]))
        .unwrap();
    repo.add_remote("origin", bare.path().to_str().unwrap())
        .unwrap();
    repo.push(&PushOptions {
        remote: Some("origin".into()),
        refspec: Some("main".into()),
        set_upstream: true,
        ..Default::default()
    })
    .unwrap();

    fs::write(repo.root().join("src/a.rs"), "pub fn a() {}\n").unwrap();
    repo.stage_files(&["src/a.rs".into()]).unwrap();
    let sha_a = repo
        .commit(&CommitOptions {
            message: "commit a".into(),
            ..Default::default()
        })
        .unwrap();
    fs::write(repo.root().join("src/b.rs"), "pub fn b() {}\n").unwrap();
    repo.stage_files(&["src/b.rs".into()]).unwrap();
    let sha_b = repo
        .commit(&CommitOptions {
            message: "commit b".into(),
            ..Default::default()
        })
        .unwrap();
    repo.create_tag("v0.9.0", None, Some("pre")).unwrap();
    repo.push_tag("origin", "v0.9.0").unwrap();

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

    // 1. Open Commit context menu and CLICK real `ctx-cm-edit-msg` item -> opens EditCommitMessage
    app_entity.update(cx, |app, cx| {
        app.open_context_menu(
            ContextMenuTarget::Commit {
                hash: sha_b.clone(),
                short_hash: sha_b[..7].to_string(),
                subject: "commit b".into(),
            },
            point(px(160.0), px(120.0)),
            cx,
        );
    });
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    let edit_msg_item = cx
        .debug_bounds("ctx-cm-edit-msg")
        .expect("Commit context menu must render Edit Commit Message item");
    cx.simulate_mouse_move(edit_msg_item.center(), None, Default::default());
    cx.simulate_click(edit_msg_item.center(), Default::default());
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    app_entity.read_with(cx, |app, _| {
        assert!(matches!(app.modal, ActiveModal::EditCommitMessage { .. }));
    });

    // Execute Edit Commit Message + Edit Commit Author + Squash Into Parent + Push Up To
    app_entity.update(cx, |app, cx| {
        app.edit_commit_message_async(sha_b.clone(), "commit b updated".into(), cx);
    });
    cx.run_until_parked();
    assert_eq!(
        repo.commit_full_message("HEAD").unwrap(),
        "commit b updated"
    );

    app_entity.update_in(cx, |app, window, cx| {
        app.open_edit_commit_author_modal("HEAD".into(), "HEAD".into(), window, cx);
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    app_entity.update(cx, |app, cx| {
        app.edit_commit_author_async(
            "HEAD".into(),
            "PathFinder Author".into(),
            "pf@dev.io".into(),
            cx,
        );
    });
    cx.run_until_parked();
    assert_eq!(repo.commit_author("HEAD").unwrap().0, "PathFinder Author");

    app_entity.update_in(cx, |app, window, cx| {
        app.open_squash_commit_modal("HEAD".into(), "HEAD".into(), false, window, cx);
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    app_entity.update(cx, |app, cx| {
        app.squash_commit_async("HEAD".into(), false, "squashed a + b".into(), cx);
    });
    cx.run_until_parked();
    assert_eq!(repo.commit_full_message("HEAD").unwrap(), "squashed a + b");

    app_entity.update(cx, |app, cx| {
        app.push_up_to_commit_async("origin".into(), "HEAD".into(), "main".into(), false, cx);
    });
    cx.run_until_parked();
    super::history_file_ops_steps::verify_file_ops_scan_and_filters(
        &app_entity,
        &repo,
        repo_dir.path(),
        repo_dir_2.path(),
        &sha_a,
        cx,
    );
}
