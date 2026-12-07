use super::common::prelude::*;

#[gpui_kit::test]
fn test_version_defaults_clean_chrome_and_about_dialog(cx: &mut TestAppContext) {
    assert_eq!(APP_VERSION, env!("CARGO_PKG_VERSION"));
    assert!(!APP_VERSION.contains("beta"));
    assert!(!PaneVisibility::default().commit);
    assert!(!PaneVisibility::default().output);

    let (repo_dir, repo) = create_temp_git_repo();
    repo.create_branch("feature-clean", None, false).unwrap();
    repo.create_tag("v0.1.0-rc1", None, Some("release candidate"))
        .unwrap();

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

    // 1. Default pane visibility: Commit & Output hidden
    app_entity.read_with(cx, |app, _| {
        assert!(!app.settings.pane_visibility.commit);
        assert!(!app.settings.pane_visibility.output);
    });

    // 2. Top-right theme toggle button (`quick-theme-cycle`) MUST be removed
    assert!(
        cx.debug_bounds("quick-theme-cycle").is_none(),
        "Top-right theme toggle button must not exist (bottom-right status bar handles theme)"
    );

    // 3. Branch & Tag rows MUST NOT render inline Ren / Merge / Delete / Push buttons
    for forbidden_id in [
        "br-ren-0",
        "br-mrg-0",
        "br-del-0",
        "br-ren-1",
        "br-mrg-1",
        "br-del-1",
        "tag-del-0",
        "tag-push-0",
    ] {
        assert!(
            cx.debug_bounds(forbidden_id).is_none(),
            "Inline branch/tag action button `{forbidden_id}` must not exist (use right-click context menu)"
        );
    }

    // 4. Open About dialog -> renders embedded logo, v0.2.0 badge, and clickable link buttons
    app_entity.update(cx, |app, cx| {
        app.modal = ActiveModal::AboutDialog;
        cx.notify();
    });
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    for link_id in [
        "abt-link-author",
        "abt-link-repo",
        "abt-link-releases",
        "abt-link-issues",
    ] {
        assert!(
            cx.debug_bounds(link_id).is_some(),
            "About dialog must render clickable external link `{link_id}`"
        );
    }
}

#[gpui_kit::test]
fn test_window_bounds_persistence_clamping_and_live_input_reactivity(cx: &mut TestAppContext) {
    let (repo_dir, repo) = create_temp_git_repo();
    fs::write(repo.root().join("src/alpha.rs"), "pub fn alpha() {}\n").unwrap();
    fs::write(repo.root().join("src/beta.rs"), "pub fn beta() {}\n").unwrap();
    repo.create_branch("feat/search-hit", None, false).unwrap();
    repo.create_branch("chore/other", None, false).unwrap();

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
            settings_path.clone(),
            Some(repo_dir.path().to_path_buf()),
            window,
            cx,
        )
    });
    cx.run_until_parked();

    // 1. Capture live window bounds & verify persistence to settings.json
    app_entity.update_in(cx, |app, window, _cx| {
        app.record_window_bounds(window, true);
    });
    let persisted = AppSettings::load_from_path(&settings_path);
    let wb = persisted
        .window_bounds
        .expect("record_window_bounds must persist window coordinates & size");
    assert!(wb.width >= 100.0 && wb.height >= 100.0);

    // Clamping off-screen coordinates recovers safely onto active display
    let clamped = WindowBoundsState {
        x: 9999.0,
        y: 9999.0,
        width: 1400.0,
        height: 900.0,
        maximized: false,
    }
    .clamp_to_displays(&[(0.0, 0.0, 1920.0, 1080.0)]);
    assert!(clamped.x >= 0.0 && clamped.x + clamped.width <= 1920.0);
    assert!(clamped.y >= 0.0 && clamped.y + clamped.height <= 1080.0);

    // 2. Live input reactivity: typing into file_filter_input narrows filtered files & caches Rc
    app_entity.update_in(cx, |app, window, cx| {
        app.file_filter_input
            .update(cx, |s, cx| s.set_value("alpha", window, cx));
        app.branch_filter_input
            .update(cx, |s, cx| s.set_value("search-hit", window, cx));
        app.commit_message_input
            .update(cx, |s, cx| s.set_value("feat: live subject", window, cx));
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });

    app_entity.update(cx, |app, cx| {
        let query = app.file_filter_input.read(cx).value().to_string();
        let filters = app.settings.file_filters.clone();
        let tab = app.active_tab_mut().unwrap();
        let (list1, _) = tab.get_filtered_files(&filters, &query);
        let (list2, _) = tab.get_filtered_files(&filters, &query);
        assert!(
            Rc::ptr_eq(&list1, &list2),
            "Repeated get_filtered_files calls with unchanged inputs must return cached Rc"
        );
        assert_eq!(list1.len(), 1);
        assert_eq!(list1[0].path, "src/alpha.rs");
    });
}

#[gpui_kit::test]
fn test_csd_root_does_not_nest_duplicate_window_border(cx: &mut TestAppContext) {
    use gpui_kit::AppContext as _;
    use gpui_kit::base::Root;
    use gpui_kit::component::window_paddings;
    use gpui_kit::{Decorations, Tiling, size};

    let settings_dir = TempDir::new().unwrap();
    let settings_path = settings_dir.path().join("settings.json");

    cx.update(|cx| {
        gpui_kit::init(cx);
        pathfinder_app::actions::bind_shortcuts(cx);
    });

    // Host `PathFinderApp` inside `gpui_kit::base::Root`, matching `gpui_kit::open_window`.
    let (_, vcx) = cx.add_window_view(|window, cx| {
        let mut settings = AppSettings::default();
        settings.updates.auto_check_on_startup = false;
        let view = cx.new(|cx| PathFinderApp::new(settings, settings_path, None, window, cx));
        Root::new(view, window, cx)
    });
    vcx.simulate_resize(size(px(1200.0), px(800.0)));
    let handle = vcx.update(|window, _| window.window_handle());
    vcx.simulate_window_decorations_change(
        handle,
        Decorations::Client {
            tiling: Tiling::default(),
        },
    );
    vcx.run_until_parked();
    let (viewport, paddings) = vcx.update(|window, cx| {
        window.draw(cx).clear(cx);
        (window.viewport_size(), window_paddings(window))
    });

    // `gpui_component`'s `RootPlugin` already wraps `Root` in a single `window_border()`
    // (shadow padding + 1px frame border). `PathFinderApp` must sit flush inside that single
    // border rather than adding a second nested inset inside `Root`'s opaque background.
    let root_bounds = vcx
        .debug_bounds("pathfinder-root")
        .expect("pathfinder-root debug bounds must be recorded");
    let frame_border = px(1.0);
    assert_eq!(root_bounds.origin.x, paddings.left + frame_border);
    assert_eq!(root_bounds.origin.y, paddings.top + frame_border);
    assert_eq!(
        root_bounds.size.width,
        viewport.width - paddings.left - paddings.right - frame_border * 2.0
    );
    assert_eq!(
        root_bounds.size.height,
        viewport.height - paddings.top - paddings.bottom - frame_border * 2.0
    );
}
