use super::common::prelude::*;

#[gpui_kit::test]
fn test_menus_overflow_scroll_bottom_notifications_and_virtualized_5000_commits(
    cx: &mut TestAppContext,
) {
    let (repo_dir, repo) = create_temp_git_repo();
    let settings_dir = TempDir::new().unwrap();
    let settings_path = settings_dir.path().join("settings.json");

    repo.create_branch("feature-ui", None, false).unwrap();
    fs::write(
        repo.root().join("src/main.rs"),
        "fn main() { println!(\"v2\"); }\n",
    )
    .unwrap();
    repo.stage_files(&["src/main.rs".into()]).unwrap();
    repo.commit(&CommitOptions {
        message: "feat: second commit".into(),
        ..Default::default()
    })
    .unwrap();
    fs::write(repo.root().join("src/extra.rs"), "// stash me\n").unwrap();
    repo.save_stash(&StashSaveOptions {
        message: Some("ui test stash".into()),
        include_untracked: true,
        keep_index: false,
        paths: Vec::new(),
    })
    .unwrap();
    fs::write(
        repo.root().join("src/main.rs"),
        "fn main() { println!(\"v3\"); }\n",
    )
    .unwrap();

    cx.update(|cx| {
        gpui_kit::init(cx);
        pathfinder_app::actions::bind_shortcuts(cx);
    });
    let (app_entity, cx) = cx.add_window_view(|window, cx| {
        let mut settings = AppSettings::default();
        settings.updates.auto_check_on_startup = false;
        PathFinderApp::new(
            settings,
            settings_path.clone(),
            Some(repo_dir.path().to_path_buf()),
            window,
            cx,
        )
    });
    cx.run_until_parked();

    // 1. Default perspective is WorkingTree, Output hidden, repo dirs collapsed
    app_entity.read_with(cx, |app, _| {
        assert_eq!(app.perspective, Perspective::WorkingTree);
        assert!(!app.settings.pane_visibility.output);
        assert!(app.settings.pane_visibility.repositories);
        assert!(app.settings.pane_visibility.branches);
        assert!(!app.active_repo_dirs_expanded);
    });

    // Draw initial frame + every top menu dropdown without panic
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    for menu in TopMenu::ALL {
        app_entity.update(cx, |app, cx| {
            app.set_open_menu(Some(menu), cx);
        });
        cx.update(|window, cx| {
            window.draw(cx).clear(cx);
        });
    }

    // 2. Toggle Output and panes from View menu actions -> verify layout mask & render cleanly
    let initial_mask =
        app_entity.read_with(cx, |app, _| app.settings.pane_visibility.layout_mask());
    app_entity.update(cx, |app, cx| {
        app.set_open_menu(None, cx);
        app.toggle_output_pane(cx);
    });
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    app_entity.read_with(cx, |app, _| {
        assert!(app.settings.pane_visibility.output);
        assert_ne!(app.settings.pane_visibility.layout_mask(), initial_mask);
    });

    app_entity.update(cx, |app, cx| {
        app.settings.reset_layout();
        cx.notify();
    });

    // 3. Verify `Repository` button starts flush-left (zero "PathFinder" badge to its left!)
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    let repo_btn = cx
        .debug_bounds("menu-btn-Repository")
        .expect("Repository menu button must exist");
    assert!(
        f32::from(repo_btn.origin.x) < 16.0,
        "Repository menu should start flush-left without a PathFinder prefix (x={})",
        f32::from(repo_btn.origin.x)
    );

    // 4. Verify menu dropdown horizontal alignment across menus
    for (menu, btn_sel, dd_sel) in [
        (
            TopMenu::Repository,
            "menu-btn-Repository",
            "menu-dd-Repository",
        ),
        (TopMenu::View, "menu-btn-View", "menu-dd-View"),
        (TopMenu::Local, "menu-btn-Local", "menu-dd-Local"),
        (TopMenu::Help, "menu-btn-Help", "menu-dd-Help"),
    ] {
        let btn_bounds = cx
            .debug_bounds(btn_sel)
            .expect("menu button bounds must exist");
        cx.simulate_mouse_down(btn_bounds.center(), MouseButton::Left, Default::default());
        cx.simulate_mouse_up(btn_bounds.center(), MouseButton::Left, Default::default());
        cx.run_until_parked();
        cx.update(|window, cx| {
            window.draw(cx).clear(cx);
        });

        let dd_bounds = cx
            .debug_bounds(dd_sel)
            .expect("menu dropdown bounds must exist");
        let dx = (f32::from(dd_bounds.origin.x) - f32::from(btn_bounds.origin.x)).abs();
        assert!(
            dx < 2.0,
            "Menu {:?} drifted horizontally: btn.x={} dd.x={}",
            menu,
            f32::from(btn_bounds.origin.x),
            f32::from(dd_bounds.origin.x)
        );
        assert!(
            dd_bounds.origin.y >= btn_bounds.bottom() - px(2.0),
            "Menu {:?} must open beneath button",
            menu
        );
    }
    super::menus_virtual_menu::verify_overflow_and_notifications(&app_entity, cx);
    super::menus_virtual_log::verify_context_and_virtual_log(&app_entity, repo_dir.path(), cx);
}
