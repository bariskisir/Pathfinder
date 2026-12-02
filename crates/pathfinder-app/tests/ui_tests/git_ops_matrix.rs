use super::common::prelude::*;

#[gpui_kit::test]
fn test_complete_git_operations_modals_and_context_menus_matrix(cx: &mut TestAppContext) {
    let (repo_dir, repo) = create_temp_git_repo();
    let bare_remote = TempDir::new().unwrap();
    repo.runner()
        .run(&GitCommandSpec::new(bare_remote.path(), ["init", "--bare"]))
        .unwrap();
    repo.add_remote("origin", bare_remote.path().to_str().unwrap())
        .unwrap();
    repo.push(&PushOptions {
        remote: Some("origin".into()),
        refspec: Some("main".into()),
        set_upstream: true,
        ..Default::default()
    })
    .unwrap();

    // Multi-line file for hunk + single-line staging/unstaging/discarding tests
    let base_content = "l1\nl2\nl3\nl4\nl5\nl6\nl7\nl8\nl9\nl10\nl11\nl12\nl13\nl14\n";
    fs::write(repo.root().join("src/multi.rs"), base_content).unwrap();
    fs::write(repo.root().join(".gitmessage"), "feat: from template\n").unwrap();
    repo.stage_files(&["src/multi.rs".into(), ".gitmessage".into()])
        .unwrap();
    let first_sha = repo
        .commit(&CommitOptions {
            message: "add multi and template".into(),
            ..Default::default()
        })
        .unwrap();

    // Second branch for compare refs & cherry-pick / revert tests
    repo.create_branch("side", None, true).unwrap();
    fs::write(repo.root().join("src/side.rs"), "pub fn side() {}\n").unwrap();
    repo.stage_files(&["src/side.rs".into()]).unwrap();
    let side_sha = repo
        .commit(&CommitOptions {
            message: "side commit".into(),
            ..Default::default()
        })
        .unwrap();
    repo.checkout("main").unwrap();

    // Edit multi.rs in 2 separated hunks + add untracked junk file
    let edited_content =
        "l1\nl2_mod\nl2_add\nl3\nl4\nl5\nl6\nl7\nl8\nl9\nl10\nl11\nl12\nl13_mod\nl14\n";
    fs::write(repo.root().join("src/multi.rs"), edited_content).unwrap();
    fs::write(repo.root().join("junk.tmp"), "remove me").unwrap();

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

    // 1. Commit validation: empty message MUST fail and return false
    app_entity.update_in(cx, |app, window, cx| {
        app.commit_message_input
            .update(cx, |s, cx| s.set_value("   ", window, cx));
        assert!(
            !app.commit_from_panel(false, window, cx),
            "empty commit message must be rejected"
        );
        // Non-empty message with 0 staged files MUST also return false
        app.commit_message_input
            .update(cx, |s, cx| s.set_value("valid message", window, cx));
        assert!(
            !app.commit_from_panel(false, window, cx),
            "commit without staged files must be rejected"
        );
    });

    // 2. Partial hunk & line stage / unstage / discard + diff options + file sorting
    app_entity.update(cx, |app, cx| {
        app.select_file("src/multi.rs".into(), false, cx);
        app.toggle_diff_view_mode(DiffViewMode::Split, cx);
        app.toggle_ignore_whitespace(cx);
        app.toggle_ignore_whitespace(cx);
        app.toggle_file_sort(FileSortColumn::State, cx);
        app.toggle_file_sort(FileSortColumn::Directory, cx);
        app.toggle_active_repo_dirs(cx);
    });
    cx.run_until_parked();

    app_entity.update(cx, |app, cx| {
        assert_eq!(app.active_tab().unwrap().current_diffs[0].hunks.len(), 2);
        app.stage_hunk(1, cx);
    });
    cx.run_until_parked();
    assert!(
        app_entity.read_with(cx, |app, _| app.active_tab().unwrap().status.staged_count()
            >= 1)
    );

    // Verify context-line cycling updates diff_context_lines live
    app_entity.update(cx, |app, cx| {
        app.cycle_diff_context_lines(cx);
        assert_eq!(app.settings.diff_context_lines, 5);
        app.settings.diff_context_lines = 3;
    });

    app_entity.update(cx, |app, cx| {
        app.set_diff_scope(DiffScope::IndexVsHead, cx);
    });
    cx.run_until_parked();
    app_entity.update(cx, |app, cx| {
        app.unstage_hunk(0, cx);
    });
    cx.run_until_parked();
    assert_eq!(
        app_entity.read_with(cx, |app, _| app.active_tab().unwrap().status.staged_count()),
        0
    );

    // Stage single file, load commit template, commit, toggle amend, undo last commit
    app_entity.update_in(cx, |app, window, cx| {
        app.load_commit_template(window, cx);
        app.stage_single_file("src/multi.rs".into(), cx);
    });
    cx.run_until_parked();
    app_entity.update_in(cx, |app, window, cx| {
        app.commit_message_input
            .update(cx, |s, cx| s.set_value("feat: multi edited", window, cx));
        assert!(app.commit_from_panel(false, window, cx));
    });
    cx.run_until_parked();
    app_entity.update_in(cx, |app, window, cx| {
        app.toggle_commit_amend(window, cx);
        app.undo_last_commit(cx);
    });
    cx.run_until_parked();

    // Unstage all + execute discard with backup stash + clean junk.tmp
    app_entity.update(cx, |app, cx| {
        app.unstage_all(cx);
    });
    cx.run_until_parked();
    app_entity.update(cx, |app, cx| {
        app.select_file("src/multi.rs".into(), false, cx);
        app.confirm_discard_selected(cx);
        app.execute_discard(&["src/multi.rs".into()], true, cx);
    });
    cx.run_until_parked();
    app_entity.update(cx, |app, cx| {
        app.execute_clean(true, false, cx);
    });
    cx.run_until_parked();
    assert!(!repo.root().join("junk.tmp").exists());
    super::git_ops_matrix_remote::verify_remote_and_compare(
        &app_entity,
        &repo,
        &first_sha,
        &side_sha,
        cx,
    );
    super::git_ops_matrix_modals::verify_context_menus_and_modals(&app_entity, &side_sha, cx);
}
