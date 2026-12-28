use super::common::prelude::*;

pub(super) fn click_sel(vcx: &mut VisualTestContext, selector: &'static str) {
    vcx.run_until_parked();
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });
    let pos =
        vcx.debug_bounds(selector).unwrap_or_else(|| panic!("missing debug_bounds for `{selector}`")).center();
    vcx.simulate_mouse_move(pos, None, Default::default());
    vcx.simulate_mouse_down(pos, MouseButton::Left, Default::default());
    vcx.simulate_mouse_up(pos, MouseButton::Left, Default::default());
    vcx.run_until_parked();
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });
}

#[gpui_kit::test]
fn test_menu_bar_order_submenus_command_palette_find_object_and_prefs(cx: &mut TestAppContext) {
    let (repo_dir, repo) = create_temp_git_repo();
    fs::write(repo.root().join("src/main.rs"), "fn main() {\r\n    println!(\"eol\");\r\n}\r\n").unwrap();
    let settings_dir = TempDir::new().unwrap();
    let settings_path = settings_dir.path().join("preferences.json");

    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::actions::bind_shortcuts(cx);
    });
    let (app, vcx) = cx.add_window_view(|window, cx| {
        let mut settings = AppSettings::default();
        settings.updates.auto_check_on_startup = false;
        PathFinderApp::new(settings, settings_path, Some(repo_dir.path().to_path_buf()), window, cx)
    });
    vcx.run_until_parked();
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });

    let expected = [
        "menu-btn-Repository",
        "menu-btn-Edit",
        "menu-btn-View",
        "menu-btn-Remote",
        "menu-btn-Local",
        "menu-btn-Branch",
        "menu-btn-Query",
        "menu-btn-Tools",
        "menu-btn-Review",
        "menu-btn-Window",
        "menu-btn-Help",
    ];
    let mut prev_right = px(-1.0);
    for sel in expected {
        let b = vcx.debug_bounds(sel).unwrap_or_else(|| panic!("missing menu button `{sel}`"));
        assert!(b.left() >= prev_right - px(1.0), "`{sel}` out of order");
        prev_right = b.right();
    }

    click_sel(vcx, "menu-btn-Branch");
    click_sel(vcx, "mi-sub-gitflow");
    assert!(vcx.debug_bounds("menu-sub-sub-gitflow").is_some(), "Git-Flow cascading submenu must open");
    click_sel(vcx, "mi-gf-cfg");
    app.read_with(vcx, |a, _| {
        assert_eq!(a.modal, ActiveModal::GitFlowConfig);
    });
    app.update(vcx, |a, cx| {
        a.modal = ActiveModal::None;
        cx.notify();
    });

    click_sel(vcx, "menu-btn-Edit");
    click_sel(vcx, "mi-clear-output");
    app.read_with(vcx, |a, _| {
        assert!(a.runner.output_log().is_empty());
    });
    click_sel(vcx, "menu-btn-Edit");
    click_sel(vcx, "mi-configure-toolbar");
    app.read_with(vcx, |a, _| {
        assert_eq!(a.modal, ActiveModal::ConfigureToolbar);
    });
    click_sel(vcx, "tbcfg-show");
    app.read_with(vcx, |a, _| assert!(!a.settings.show_toolbar));
    click_sel(vcx, "tbcfg-show");

    assert!(vcx.debug_bounds("tb-log").is_none());
    assert!(vcx.debug_bounds("persp-Review").is_some());
    click_sel(vcx, "tbcfg-btn-log");
    assert!(vcx.debug_bounds("tb-log").is_some());
    click_sel(vcx, "tbcfg-btn-review");
    assert!(vcx.debug_bounds("persp-Review").is_none());
    click_sel(vcx, "tbcfg-reset");
    app.read_with(vcx, |a, _| {
        assert!(a.settings.show_toolbar);
        assert!(a.settings.toolbar_buttons.blame);
        assert!(!a.settings.toolbar_buttons.log);
        assert!(!a.settings.toolbar_buttons.investigate);
        assert!(!a.settings.toolbar_buttons.conflicts);
        assert!(a.settings.toolbar_buttons.review);
    });
    assert!(vcx.debug_bounds("tb-log").is_none());
    assert!(vcx.debug_bounds("persp-Review").is_some());
    click_sel(vcx, "tbcfg-ok");

    click_sel(vcx, "menu-btn-Help");
    click_sel(vcx, "mi-h-find-cmd");
    app.read_with(vcx, |a, _| {
        assert_eq!(a.modal, ActiveModal::CommandPalette);
    });
    assert!(vcx.debug_bounds("cmd-palette-list").is_some());
    app.update_in(vcx, |a, w, cx| {
        a.modal_input_1.update(cx, |s, cx| s.set_value("about", w, cx));
        cx.notify();
    });
    click_sel(vcx, "cmd-pal-about");
    app.read_with(vcx, |a, _| {
        assert_eq!(a.modal, ActiveModal::AboutDialog);
    });
    app.update(vcx, |a, cx| {
        a.modal = ActiveModal::None;
        cx.notify();
    });

    click_sel(vcx, "menu-btn-Help");
    click_sel(vcx, "mi-h-find-obj");
    app.read_with(vcx, |a, _| {
        assert!(matches!(a.modal, ActiveModal::FindObject { .. }));
    });
    assert!(vcx.debug_bounds("find-obj-list").is_some());
    click_sel(vcx, "find-obj-close");

    app.update_in(vcx, |a, w, cx| {
        a.open_preferences_modal(PrefsTab::Workspace, w, cx);
    });
    vcx.run_until_parked();
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });
    let content_panel = vcx.debug_bounds("prefs-content-panel").expect("prefs-content-panel must render");
    for card_sel in ["pr-mw-wt", "pr-mw-standard", "pr-mw-log"] {
        let card =
            vcx.debug_bounds(card_sel).unwrap_or_else(|| panic!("missing startup perspective card `{card_sel}`"));
        assert!(
            card.right() <= content_panel.right() + px(1.0),
            "`{card_sel}` right edge {} overflows content panel right {}",
            f32::from(card.right()),
            f32::from(content_panel.right()),
        );
    }

    app.update_in(vcx, |a, w, cx| {
        a.open_user_git_config_modal(true, w, cx);
    });
    vcx.run_until_parked();
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });
    app.read_with(vcx, |a, _| {
        assert_eq!(a.modal, ActiveModal::Preferences(PrefsTab::GitConfig));
    });
    assert!(vcx.debug_bounds("gcfg-tab-User").is_some());
    app.update_in(vcx, |a, w, cx| {
        a.modal_input_1.update(cx, |s, cx| s.set_value("Jane Doe", w, cx));
        a.modal = ActiveModal::Preferences(PrefsTab::LowLevel);
        cx.notify();
    });
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });
    assert!(vcx.debug_bounds("prefs-lowlevel-table").is_some());
    app.read_with(vcx, |a, cx| {
        assert_eq!(a.prefs_low_level_filter_input.read(cx).value().as_str(), "");
        assert_eq!(a.prefs_shortcuts_filter_input.read(cx).value().as_str(), "");
    });
    app.update_in(vcx, |a, w, cx| {
        a.prefs_low_level_filter_input.update(cx, |s, cx| s.set_value("diff", w, cx));
        a.modal = ActiveModal::Preferences(PrefsTab::Shortcuts);
        cx.notify();
    });
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });
    app.read_with(vcx, |a, cx| {
        assert_eq!(a.prefs_low_level_filter_input.read(cx).value().as_str(), "diff");
        assert_eq!(a.prefs_shortcuts_filter_input.read(cx).value().as_str(), "");
    });
    app.update_in(vcx, |a, w, cx| {
        a.prefs_shortcuts_filter_input.update(cx, |s, cx| s.set_value("commit", w, cx));
        cx.notify();
    });
    app.read_with(vcx, |a, cx| {
        assert_eq!(a.prefs_low_level_filter_input.read(cx).value().as_str(), "diff");
        assert_eq!(a.prefs_shortcuts_filter_input.read(cx).value().as_str(), "commit");
    });
}

#[gpui_kit::test]
fn window_menu_manages_views_and_reuses_log(cx: &mut TestAppContext) {
    let (dir, repo) = create_temp_git_repo();
    let settings_dir = TempDir::new().unwrap();
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::actions::bind_shortcuts(cx);
    });
    let (app, v) = cx.add_window_view(|w, cx| {
        let mut settings = AppSettings::default();
        settings.updates.auto_check_on_startup = false;
        PathFinderApp::new(
            settings,
            settings_dir.path().join("preferences.json"),
            Some(dir.path().to_owned()),
            w,
            cx,
        )
    });
    v.run_until_parked();
    let hash = repo.status(false).unwrap().branch.oid.unwrap();
    app.update(v, |a, cx| {
        let tab = a.active_tab_mut().unwrap();
        tab.remotes.push(crate::git::RemoteInfo {
            name: "origin".into(),
            fetch_url: "git@github.com:example/project.git".into(),
            push_url: String::new(),
        });
        tab.selected_commit_hash = Some(hash.clone());
        cx.notify();
    });
    click_sel(v, "menu-btn-Edit");
    click_sel(v, "mi-copy-link");
    assert_eq!(
        v.read_from_clipboard().and_then(|c| c.text()),
        Some(format!("https://github.com/example/project/commit/{hash}"))
    );
    let before = app.read_with(v, |a, _| a.settings.pane_visibility.clone());
    click_sel(v, "menu-btn-Window");
    click_sel(v, "mi-w-maximize-view");
    assert!(v.debug_bounds("pane-files").is_some());
    assert!(v.debug_bounds("pane-branches").is_none());
    v.simulate_keystrokes("shift-f11");
    v.run_until_parked();
    app.read_with(v, |a, _| {
        assert!(a.maximized_pane.is_none());
        assert_eq!(a.settings.pane_visibility, before);
    });
    click_sel(v, "menu-btn-Window");
    click_sel(v, "mi-w-hide-view");
    assert!(v.debug_bounds("pane-files").is_none());
    let shortcut = if cfg!(target_os = "macos") { "cmd-shift-3" } else { "ctrl-shift-3" };
    v.simulate_keystrokes(shortcut);
    v.run_until_parked();
    app.read_with(v, |a, _| assert!(a.settings.pane_visibility.files));
    use gpui_kit::VisualContext as _;
    let main = v.window_handle();
    for _ in 0..2 {
        click_sel(v, "menu-btn-Window");
        click_sel(v, "mi-w-log");
        v.read(|cx| {
            let windows = crate::state::registered_main_windows(cx);
            assert_eq!(windows.len(), 2);
            let (_, log) = windows.iter().find(|(h, _)| *h != main).unwrap();
            let log = log.read(cx);
            assert_eq!(log.perspective, crate::foundation::Perspective::LogGraph);
            assert_eq!(log.active_tab().unwrap().repo.root(), repo.root());
            assert_eq!(log.settings.default_perspective, crate::foundation::Perspective::WorkingTree);
        });
    }
    v.simulate_keystrokes("alt-4");
    v.run_until_parked();
    for visible in [false, true] {
        v.simulate_keystrokes("shift-f11");
        v.run_until_parked();
        v.update(|w, cx| w.draw(cx).clear(cx));
        assert_eq!(v.debug_bounds("lg-commit-diff").is_some(), visible);
    }
}
