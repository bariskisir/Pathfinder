use super::common::prelude::*;

#[gpui_kit::test]
fn test_blame_tracked_file_picker_and_switching(cx: &mut TestAppContext) {
    let (repo_dir, repo) = create_temp_git_repo();
    fs::write(repo.root().join("src/lib.rs"), "pub fn v1() {}\n").unwrap();
    fs::write(repo.root().join("README.md"), "# PathFinder\n").unwrap();
    repo.stage_files(&["src/lib.rs".into(), "README.md".into()])
        .unwrap();
    let rev1 = repo
        .commit(&CommitOptions {
            message: "add lib and readme".into(),
            ..Default::default()
        })
        .unwrap();

    fs::write(
        repo.root().join("src/lib.rs"),
        "pub fn v1() {}\npub fn v2() {}\n",
    )
    .unwrap();
    repo.stage_files(&["src/lib.rs".into()]).unwrap();
    repo.commit(&CommitOptions {
        message: "extend lib".into(),
        ..Default::default()
    })
    .unwrap();

    // Add an untracked file so selecting it tests that Blame skips untracked files
    fs::write(repo.root().join("untracked_scratch.tmp"), "temp\n").unwrap();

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

    // 1. With untracked file selected, opening Blame with None must STILL load all tracked files
    app_entity.update(cx, |app, cx| {
        app.select_file("untracked_scratch.tmp".into(), false, cx);
        app.open_blame(None, None, cx);
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });

    app_entity.read_with(cx, |app, _| match &app.active_tab().unwrap().special_view {
        ActiveSpecialView::Blame {
            path,
            lines,
            tracked_files,
            ..
        } => {
            assert_ne!(path, "untracked_scratch.tmp");
            assert!(!lines.is_empty());
            assert!(tracked_files.contains(&"src/main.rs".to_string()));
            assert!(tracked_files.contains(&"src/lib.rs".to_string()));
            assert!(tracked_files.contains(&"README.md".to_string()));
        }
        other => panic!("expected ActiveSpecialView::Blame, got {other:?}"),
    });

    // 2. Switch tracked file to `src/lib.rs` and filter sidebar via `blame_file_filter_input`
    app_entity.update_in(cx, |app, window, cx| {
        app.blame_file_filter_input
            .update(cx, |s, cx| s.set_value("lib", window, cx));
        app.open_blame(Some("src/lib.rs".into()), None, cx);
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });

    app_entity.read_with(cx, |app, _| {
        if let ActiveSpecialView::Blame { path, lines, .. } =
            &app.active_tab().unwrap().special_view
        {
            assert_eq!(path, "src/lib.rs");
            assert_eq!(lines.len(), 2);
            assert!(lines[1].content.contains("v2"));
        } else {
            panic!("expected Blame view on src/lib.rs");
        }
    });

    // 3. Blame an earlier revision of `src/lib.rs`
    app_entity.update(cx, |app, cx| {
        app.open_blame(Some("src/lib.rs".into()), Some(rev1.clone()), cx);
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });

    app_entity.read_with(cx, |app, _| {
        if let ActiveSpecialView::Blame {
            revision, lines, ..
        } = &app.active_tab().unwrap().special_view
        {
            assert_eq!(revision.as_deref(), Some(rev1.as_str()));
            assert_eq!(lines.len(), 1);
        } else {
            panic!("expected Blame view on prior revision");
        }
    });
}
