use super::common::prelude::*;

fn click_sel(vcx: &mut VisualTestContext, selector: &'static str) {
    vcx.run_until_parked();
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });
    let pos = vcx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("missing debug_bounds for `{selector}`"))
        .center();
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
    fs::write(
        repo.root().join("src/main.rs"),
        "fn main() {\r\n    println!(\"eol\");\r\n}\r\n",
    )
    .unwrap();
    let settings_dir = TempDir::new().unwrap();
    let settings_path = settings_dir.path().join("settings.json");

    cx.update(|cx| {
        gpui_kit::init(cx);
        pathfinder_app::actions::bind_shortcuts(cx);
    });
    let (app, vcx) = cx.add_window_view(|window, cx| {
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
    vcx.run_until_parked();
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });

    // 1. Verify exact left-to-right top menu order (Remote before Local)
    let expected = [
        "menu-btn-Repository",
        "menu-btn-Edit",
        "menu-btn-View",
        "menu-btn-Remote",
        "menu-btn-Local",
        "menu-btn-Branch",
        "menu-btn-Query",
        "menu-btn-Tools",
        "menu-btn-Window",
        "menu-btn-Help",
    ];
    let mut prev_right = px(-1.0);
    for sel in expected {
        let b = vcx
            .debug_bounds(sel)
            .unwrap_or_else(|| panic!("missing menu button `{sel}`"));
        assert!(b.left() >= prev_right - px(1.0), "`{sel}` out of order");
        prev_right = b.right();
    }

    // 2. Cascading submenu: Branch -> Git-Flow -> Configure...
    click_sel(vcx, "menu-btn-Branch");
    click_sel(vcx, "mi-sub-gitflow");
    assert!(
        vcx.debug_bounds("menu-sub-sub-gitflow").is_some(),
        "Git-Flow cascading submenu must open"
    );
    click_sel(vcx, "mi-gf-cfg");
    app.read_with(vcx, |a, _| {
        assert_eq!(a.modal, ActiveModal::GitFlowConfig);
    });
    app.update(vcx, |a, cx| {
        a.modal = ActiveModal::None;
        cx.notify();
    });

    // 3. Edit -> Clear Output & Configure Toolbar modal toggling toolbar visibility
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
    // Granular Inspect (default Blame-only) and Perspectives button toggles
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

    // 4. Help -> Find Command (Command Palette) live filter & execute command
    click_sel(vcx, "menu-btn-Help");
    click_sel(vcx, "mi-h-find-cmd");
    app.read_with(vcx, |a, _| {
        assert_eq!(a.modal, ActiveModal::CommandPalette);
    });
    assert!(vcx.debug_bounds("cmd-palette-list").is_some());
    app.update_in(vcx, |a, w, cx| {
        a.modal_input_1
            .update(cx, |s, cx| s.set_value("about", w, cx));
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

    // 5. Help -> Find Object searches tracked files & branches
    click_sel(vcx, "menu-btn-Help");
    click_sel(vcx, "mi-h-find-obj");
    app.read_with(vcx, |a, _| {
        assert!(matches!(a.modal, ActiveModal::FindObject { .. }));
    });
    assert!(vcx.debug_bounds("find-obj-list").is_some());
    click_sel(vcx, "find-obj-close");

    // 6. Preferences Main Window startup cards must not overflow horizontally
    app.update_in(vcx, |a, w, cx| {
        a.open_preferences_modal(PrefsTab::Workspace, w, cx);
    });
    vcx.run_until_parked();
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });
    let content_panel = vcx
        .debug_bounds("prefs-content-panel")
        .expect("prefs-content-panel must render");
    for card_sel in ["pr-mw-wt", "pr-mw-standard", "pr-mw-log"] {
        let card = vcx
            .debug_bounds(card_sel)
            .unwrap_or_else(|| panic!("missing startup perspective card `{card_sel}`"));
        assert!(
            card.right() <= content_panel.right() + px(1.0),
            "`{card_sel}` right edge {} overflows content panel right {}",
            f32::from(card.right()),
            f32::from(content_panel.right()),
        );
    }

    // 7. Opening Git Config must NOT populate Low-level Properties or Shortcuts filters,
    //    and both filters must remain completely independent.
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
        a.modal_input_1
            .update(cx, |s, cx| s.set_value("Jane Doe", w, cx));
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
        a.prefs_low_level_filter_input
            .update(cx, |s, cx| s.set_value("diff", w, cx));
        a.modal = ActiveModal::Preferences(PrefsTab::Shortcuts);
        cx.notify();
    });
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });
    app.read_with(vcx, |a, cx| {
        assert_eq!(
            a.prefs_low_level_filter_input.read(cx).value().as_str(),
            "diff"
        );
        assert_eq!(a.prefs_shortcuts_filter_input.read(cx).value().as_str(), "");
    });
    app.update_in(vcx, |a, w, cx| {
        a.prefs_shortcuts_filter_input
            .update(cx, |s, cx| s.set_value("commit", w, cx));
        cx.notify();
    });
    app.read_with(vcx, |a, cx| {
        assert_eq!(
            a.prefs_low_level_filter_input.read(cx).value().as_str(),
            "diff"
        );
        assert_eq!(
            a.prefs_shortcuts_filter_input.read(cx).value().as_str(),
            "commit"
        );
    });
}
