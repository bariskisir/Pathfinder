use super::common::prelude::*;

#[gpui_kit::test]
fn test_double_click_conflict_opens_3pane_conflict_solver_and_resolves_cleanly(
    cx: &mut TestAppContext,
) {
    let (repo_dir, repo) = create_temp_git_repo();

    // Seed a file with two separated regions so a merge generates 2 distinct conflict blocks
    let base = "header\nblock_a = base\nmid1\nmid2\nmid3\nmid4\nblock_b = base\nfooter\n";
    fs::write(repo.root().join("src/conflict.rs"), base).unwrap();
    repo.stage_all().unwrap();
    repo.commit(&CommitOptions {
        message: "base conflict file".into(),
        ..Default::default()
    })
    .unwrap();

    repo.create_branch("incoming", None, true).unwrap();
    let theirs = "header\nblock_a = theirs\nmid1\nmid2\nmid3\nmid4\nblock_b = theirs\nfooter\n";
    fs::write(repo.root().join("src/conflict.rs"), theirs).unwrap();
    repo.stage_all().unwrap();
    repo.commit(&CommitOptions {
        message: "theirs edits".into(),
        ..Default::default()
    })
    .unwrap();

    repo.checkout("main").unwrap();
    let ours = "header\nblock_a = ours\nmid1\nmid2\nmid3\nmid4\nblock_b = ours\nfooter\n";
    fs::write(repo.root().join("src/conflict.rs"), ours).unwrap();
    repo.stage_all().unwrap();
    repo.commit(&CommitOptions {
        message: "ours edits".into(),
        ..Default::default()
    })
    .unwrap();

    // Trigger genuine 2-block merge conflict
    let _ = repo.merge("incoming", MergeMode::NoFastForward, false);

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
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });

    // Double-click conflicted `file-row-0` -> MUST open 3-pane Conflict Solver (`Ours | Merged | Theirs`)!
    let row0 = cx
        .debug_bounds("file-row-0")
        .expect("conflicted file-row-0 must exist");
    simulate_double_click(cx, row0.center());
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });

    assert!(
        cx.debug_bounds("conflict-solver-view").is_some(),
        "Double-clicking conflicted file must open full-screen 3-pane Conflict Solver"
    );

    // Verify 2 conflict blocks & Prev/Next conflict navigation
    let cs_next = cx.debug_bounds("cs-next").expect("cs-next must exist");
    cx.simulate_mouse_move(cs_next.center(), None, Default::default());
    cx.simulate_click(cs_next.center(), Default::default());
    cx.run_until_parked();
    assert_eq!(
        app_entity.read_with(cx, |app, _| app.conflict_current_idx),
        1
    );

    let cs_prev = cx.debug_bounds("cs-prev").expect("cs-prev must exist");
    cx.simulate_mouse_move(cs_prev.center(), None, Default::default());
    cx.simulate_click(cs_prev.center(), Default::default());
    cx.run_until_parked();
    assert_eq!(
        app_entity.read_with(cx, |app, _| app.conflict_current_idx),
        0
    );

    super::conflict_3pane_resolve::verify_resolutions_and_save(&app_entity, &repo, cx);
}
