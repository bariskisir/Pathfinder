use super::common::prelude::*;

#[gpui_kit::test]
fn test_missing_system_git_alert_on_startup_and_advanced_views(cx: &mut TestAppContext) {
    let (repo_dir, _repo) = create_temp_git_repo();
    let settings_dir = TempDir::new().unwrap();
    let settings_path = settings_dir.path().join("settings.json");

    cx.update(|cx| {
        gpui_kit::init(cx);
        pathfinder_app::actions::bind_shortcuts(cx);
    });

    // 1. Start with a missing/nonexistent Git executable -> MUST open GitMissing dialog immediately
    let (app_entity, cx) = cx.add_window_view(|window, cx| {
        let mut settings = AppSettings::default();
        settings.updates.auto_check_on_startup = false;
        settings.git_executable = Some(std::path::PathBuf::from(
            "definitely_missing_git_exe_pathfinder_test",
        ));
        PathFinderApp::new(settings, settings_path.clone(), None, window, cx)
    });
    cx.run_until_parked();

    app_entity.read_with(cx, |app, _| {
        assert!(!app.git_installation.is_available());
        assert_eq!(app.modal, ActiveModal::GitMissing);
    });

    // 2. Recover by re-checking system PATH Git -> closes GitMissing dialog cleanly
    app_entity.update_in(cx, |app, _, cx| {
        let ok = app.recheck_system_git(None, cx);
        assert!(ok);
        assert!(app.git_installation.is_available());
        assert_eq!(app.modal, ActiveModal::None);
        app.open_repository_path(repo_dir.path().to_path_buf(), cx)
            .unwrap();
    });
    cx.run_until_parked();

    app_entity.update_in(cx, |app, _, cx| {
        app.open_file_history(Some("src/main.rs".into()), cx);
    });
    cx.run_until_parked();
    app_entity.read_with(cx, |app, _| {
        assert!(matches!(
            app.active_tab().unwrap().special_view,
            ActiveSpecialView::FileHistory { .. }
        ));
    });

    app_entity.update_in(cx, |app, window, cx| {
        app.open_grep_search(window, cx);
        app.modal_input_1
            .update(cx, |s, cx| s.set_value("main", window, cx));
        app.execute_grep_search(cx);
    });
    cx.run_until_parked();
    app_entity.read_with(cx, |app, _| {
        if let ActiveSpecialView::GrepSearch { matches, .. } =
            &app.active_tab().unwrap().special_view
        {
            assert!(!matches.is_empty());
        } else {
            panic!("expected GrepSearch view");
        }
    });

    app_entity.update_in(cx, |app, window, cx| {
        app.open_lfs_manager(window, cx);
    });
    cx.run_until_parked();
    app_entity.read_with(cx, |app, _| {
        assert!(matches!(app.modal, ActiveModal::LfsManager { .. }));
    });

    app_entity.update_in(cx, |app, window, cx| {
        app.open_notes_manager(None, String::new(), window, cx);
    });
    cx.run_until_parked();
    app_entity.read_with(cx, |app, _| {
        assert!(matches!(app.modal, ActiveModal::NotesManager { .. }));
    });

    app_entity.update_in(cx, |app, window, cx| {
        app.open_sparse_checkout_manager(window, cx);
    });
    cx.run_until_parked();
    app_entity.read_with(cx, |app, _| {
        assert!(matches!(
            app.modal,
            ActiveModal::SparseCheckoutManager { .. }
        ));
    });

    app_entity.update_in(cx, |app, window, cx| {
        app.open_rerere_manager(window, cx);
    });
    cx.run_until_parked();
    app_entity.read_with(cx, |app, _| {
        assert!(matches!(app.modal, ActiveModal::RerereManager { .. }));
    });

    app_entity.update_in(cx, |app, window, cx| {
        app.open_hooks_manager(window, cx);
    });
    cx.run_until_parked();
    app_entity.read_with(cx, |app, _| {
        assert!(matches!(app.modal, ActiveModal::HooksManager { .. }));
    });

    app_entity.update_in(cx, |app, _, cx| {
        app.open_clean_dialog(true, false, cx);
    });
    cx.run_until_parked();
    app_entity.read_with(cx, |app, _| {
        assert!(matches!(app.modal, ActiveModal::CleanWorkingTree { .. }));
    });
}
