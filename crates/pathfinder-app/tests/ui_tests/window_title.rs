use super::common::prelude::*;

#[gpui_kit::test]
fn test_dynamic_window_title_repo_branch_version_and_views(cx: &mut TestAppContext) {
    let (repo_dir, repo) = create_temp_git_repo();
    repo.create_branch("feature-title", None, false).unwrap();

    let settings_dir = TempDir::new().unwrap();
    let settings_path = settings_dir.path().join("settings.json");

    cx.update(|cx| {
        gpui_kit::init(cx);
        pathfinder_app::actions::bind_shortcuts(cx);
    });
    let (app_entity, cx) = cx.add_window_view(|window, cx| {
        let mut settings = AppSettings::default();
        settings.updates.auto_check_on_startup = false;
        PathFinderApp::new(settings, settings_path, None, window, cx)
    });
    cx.run_until_parked();

    // 1. Close any auto-opened CWD repo -> bare title must contain Pathfinder + version
    app_entity.update(cx, |app, cx| {
        while !app.tabs.is_empty() {
            app.close_tab(0, cx);
        }
    });
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    app_entity.read_with(cx, |app, _| {
        let title = app.formatted_window_title();
        assert_eq!(title, format!("Pathfinder v{APP_VERSION}"));
        assert_eq!(app.last_window_title, title);
    });

    // 2. Open repo -> title must include repo name, [main], path, and version
    app_entity.update(cx, |app, cx| {
        app.open_repository_path(repo_dir.path().to_path_buf(), cx)
            .unwrap();
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    let expected_repo_name = repo.repo_name();
    app_entity.read_with(cx, |app, _| {
        let title = app.formatted_window_title();
        assert!(title.contains(&expected_repo_name));
        assert!(title.contains("[main]"));
        assert!(title.contains(&format!("Pathfinder v{APP_VERSION}")));
        assert_eq!(app.last_window_title, title);
    });

    // 3. Switch perspectives & Blame view -> title remains invariant (never includes perspective/view)
    let base_title = app_entity.read_with(cx, |app, _| app.formatted_window_title());
    app_entity.update(cx, |app, cx| {
        app.set_perspective(Perspective::LogGraph, cx);
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    app_entity.read_with(cx, |app, _| {
        let title = app.formatted_window_title();
        assert_eq!(title, base_title);
        assert!(!title.contains("Log Graph"));
        assert!(title.contains(&format!("v{APP_VERSION}")));
    });

    app_entity.update(cx, |app, cx| {
        app.open_blame(Some("src/main.rs".into()), None, cx);
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    app_entity.read_with(cx, |app, _| {
        let title = app.formatted_window_title();
        assert_eq!(title, base_title);
        assert!(!title.contains("Blame"));
        assert!(!title.contains("src/main.rs"));
    });

    // 4. Checkout another branch -> title immediately reflects `[feature-title]`
    app_entity.update(cx, |app, cx| {
        app.close_special_view(cx);
        app.set_perspective(Perspective::WorkingTree, cx);
        app.checkout_ref("feature-title", cx);
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    app_entity.read_with(cx, |app, _| {
        let title = app.formatted_window_title();
        assert!(title.contains("[feature-title]"));
        assert!(title.contains(&expected_repo_name));
    });
}
