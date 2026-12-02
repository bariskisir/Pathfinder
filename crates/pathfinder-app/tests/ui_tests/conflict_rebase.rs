use super::common::prelude::*;

#[gpui_kit::test]
fn test_conflict_solver_and_interactive_rebase_ui_flows(cx: &mut TestAppContext) {
    let (repo_dir, repo) = create_temp_git_repo();
    let settings_dir = TempDir::new().unwrap();
    let settings_path = settings_dir.path().join("settings.json");

    // 1. Create a genuine merge conflict and resolve it via Conflict Solver UI state
    repo.create_branch("feat", None, true).unwrap();
    fs::write(
        repo.root().join("src/main.rs"),
        "fn main() { /* theirs */ }\n",
    )
    .unwrap();
    repo.stage_files(&["src/main.rs".into()]).unwrap();
    repo.commit(&CommitOptions {
        message: "feat change".into(),
        ..Default::default()
    })
    .unwrap();

    repo.checkout("main").unwrap();
    fs::write(
        repo.root().join("src/main.rs"),
        "fn main() { /* ours */ }\n",
    )
    .unwrap();
    repo.stage_files(&["src/main.rs".into()]).unwrap();
    repo.commit(&CommitOptions {
        message: "main change".into(),
        ..Default::default()
    })
    .unwrap();
    let _ = repo.merge("feat", MergeMode::NoFastForward, false);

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

    app_entity.update_in(cx, |app, _, cx| {
        assert_eq!(app.active_tab().unwrap().status.conflict_count(), 1);
        app.open_conflict_solver(None, cx);
    });
    cx.run_until_parked();

    app_entity.update_in(cx, |app, _, cx| {
        assert!(matches!(
            app.active_tab().unwrap().special_view,
            ActiveSpecialView::ConflictSolver(_)
        ));
        app.resolve_conflict_block(0, ConflictResolution::Theirs, cx);
        app.save_conflict_solver(true, cx);
    });
    cx.run_until_parked();

    app_entity.update_in(cx, |app, _, cx| {
        app.continue_in_progress_op(cx);
    });
    cx.run_until_parked();

    app_entity.read_with(cx, |app, _| {
        assert_eq!(app.active_tab().unwrap().status.conflict_count(), 0);
        assert_eq!(
            fs::read_to_string(repo.root().join("src/main.rs")).unwrap(),
            "fn main() { /* theirs */ }\n"
        );
    });

    // 2. Test Visual Interactive Rebase UI flow + Git-Flow init inside app state
    let base_sha = repo
        .commit(&CommitOptions {
            message: "base for rebase".into(),
            allow_empty: true,
            ..Default::default()
        })
        .unwrap();
    fs::write(repo.root().join("a.txt"), "1\n").unwrap();
    repo.stage_files(&["a.txt".into()]).unwrap();
    repo.commit(&CommitOptions {
        message: "commit a".into(),
        ..Default::default()
    })
    .unwrap();
    fs::write(repo.root().join("b.txt"), "2\n").unwrap();
    repo.stage_files(&["b.txt".into()]).unwrap();
    repo.commit(&CommitOptions {
        message: "commit b".into(),
        ..Default::default()
    })
    .unwrap();

    app_entity.update_in(cx, |app, _, cx| {
        app.refresh_active_repo(cx);
    });
    cx.run_until_parked();

    app_entity.update_in(cx, |app, _, cx| {
        app.open_interactive_rebase(base_sha.clone(), cx);
    });
    cx.run_until_parked();

    app_entity.update_in(cx, |app, _, cx| {
        assert!(matches!(
            app.active_tab().unwrap().special_view,
            ActiveSpecialView::InteractiveRebase { .. }
        ));
        app.set_rebase_action(1, RebaseAction::Fixup, cx);
        app.execute_interactive_rebase(cx);
    });
    cx.run_until_parked();

    app_entity.update_in(cx, |app, window, cx| {
        let cfg = GitFlowConfig::default();
        app.active_tab().unwrap().repo.git_flow_init(&cfg).unwrap();
        app.refresh_active_repo(cx);
        app.open_git_flow_config_modal(window, cx);
    });
    cx.run_until_parked();

    app_entity.read_with(cx, |app, _| {
        let tab = app.active_tab().unwrap();
        assert!(tab.git_flow_cfg.is_some());
        assert_eq!(tab.status.branch.head_name.as_deref(), Some("develop"));
    });
}
