use super::common::prelude::*;
use pathfinder_app::state::SplitFocusArea;
use pathfinder_core::Perspective;

fn draw(vcx: &mut VisualTestContext) {
    vcx.run_until_parked();
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });
}

fn click_sel(vcx: &mut VisualTestContext, sel: &'static str) {
    draw(vcx);
    let pos = vcx
        .debug_bounds(sel)
        .unwrap_or_else(|| panic!("missing debug_bounds `{sel}`"))
        .center();
    vcx.simulate_mouse_move(pos, None, Default::default());
    vcx.simulate_click(pos, Default::default());
    draw(vcx);
}

fn ci_selected_idx(app: &Entity<PathFinderApp>, vcx: &VisualTestContext) -> usize {
    app.read_with(vcx, |a, _| match a.modal {
        ActiveModal::CommitInspector {
            selected_file_idx, ..
        } => selected_file_idx,
        ref other => panic!("expected CommitInspector, got {other:?}"),
    })
}

fn commit_diff_y(app: &Entity<PathFinderApp>, vcx: &VisualTestContext) -> f32 {
    app.read_with(vcx, |a, _| {
        f32::from(
            a.active_tab()
                .unwrap()
                .commit_diff_scroll_handle
                .base_handle()
                .offset()
                .y,
        )
    })
}

#[gpui_kit::test]
fn test_commit_inspector_and_code_diff_keyboard_arrow_navigation(cx: &mut TestAppContext) {
    let (repo_dir, repo) = create_temp_git_repo();
    let long_a: String = (1..=120).map(|i| format!("let a_{i} = {i};\n")).collect();
    let long_b: String = (1..=120).map(|i| format!("let b_{i} = {i};\n")).collect();
    fs::write(repo.root().join("src/alpha.rs"), &long_a).unwrap();
    fs::write(repo.root().join("src/beta.rs"), &long_b).unwrap();
    fs::write(repo.root().join("src/gamma.rs"), "pub fn g() {}\n").unwrap();
    repo.stage_all().unwrap();
    repo.commit(&CommitOptions {
        message: "multi-file commit".into(),
        ..Default::default()
    })
    .unwrap();

    let edited_a: String = (1..=120)
        .map(|i| format!("let a_{i} = {};\n", i * 10))
        .collect();
    fs::write(repo.root().join("src/alpha.rs"), &edited_a).unwrap();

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
    draw(vcx);

    // 1. Double-click top commit -> CommitInspector opens focused on Changed Files; arrows move!
    let jrn0 = vcx.debug_bounds("jrn-0").expect("jrn-0");
    simulate_double_click(vcx, jrn0.center());
    draw(vcx);
    draw(vcx);
    assert_eq!(ci_selected_idx(&app, vcx), 0);
    app.read_with(vcx, |a, _| {
        assert_eq!(a.commit_inspector_focus, SplitFocusArea::List);
    });

    vcx.simulate_keystrokes("down");
    draw(vcx);
    assert_eq!(ci_selected_idx(&app, vcx), 1);
    vcx.simulate_keystrokes("end");
    draw(vcx);
    assert_eq!(ci_selected_idx(&app, vcx), 2);
    vcx.simulate_keystrokes("home");
    draw(vcx);
    assert_eq!(ci_selected_idx(&app, vcx), 0);

    // 2. Click inside CommitInspector diff code -> PageDown scrolls code without changing file!
    click_sel(vcx, "ci-diff-box");
    app.read_with(vcx, |a, _| {
        assert_eq!(a.commit_inspector_focus, SplitFocusArea::Code);
    });
    vcx.simulate_keystrokes("pagedown");
    draw(vcx);
    assert_eq!(ci_selected_idx(&app, vcx), 0);
    assert!(commit_diff_y(&app, vcx) < 0.0);
    vcx.simulate_keystrokes("home");
    draw(vcx);
    assert_eq!(commit_diff_y(&app, vcx), 0.0);

    // Tab switches back to files list; Enter opens File Compare; closing returns; Escape closes.
    vcx.simulate_keystrokes("tab");
    draw(vcx);
    vcx.simulate_keystrokes("down");
    draw(vcx);
    assert_eq!(ci_selected_idx(&app, vcx), 1);
    vcx.simulate_keystrokes("enter");
    draw(vcx);
    draw(vcx);
    app.read_with(vcx, |a, _| {
        assert!(matches!(
            a.active_tab().unwrap().special_view,
            ActiveSpecialView::FileCompare { ref path, .. } if path == "src/beta.rs"
        ));
    });
    app.update(
        vcx,
        pathfinder_app::state::PathFinderApp::close_special_view,
    );
    draw(vcx);
    assert_eq!(ci_selected_idx(&app, vcx), 1);
    vcx.simulate_keystrokes("escape");
    draw(vcx);
    app.read_with(vcx, |a, _| assert_eq!(a.modal, ActiveModal::None));

    // 3. Click inside Working Tree Changes code pane -> PageDown scrolls diff!
    click_sel(vcx, "pane-changes");
    app.read_with(vcx, |a, _| assert_eq!(a.focused_pane, FocusedPane::Changes));
    vcx.simulate_keystrokes("pagedown");
    draw(vcx);
    app.read_with(vcx, |a, _| {
        let y = f32::from(
            a.active_tab()
                .unwrap()
                .diff_scroll_handle
                .base_handle()
                .offset()
                .y,
        );
        assert!(y < 0.0, "PageDown in Changes must scroll diff, got {y}");
    });

    // 4. Switch to Log Graph -> click Commit Files -> Down advances; click Commit Diff -> scrolls!
    app.update(vcx, |a, cx| a.set_perspective(Perspective::LogGraph, cx));
    draw(vcx);
    draw(vcx);
    click_sel(vcx, "lg-cf-0");
    app.read_with(vcx, |a, _| {
        assert_eq!(a.focused_pane, FocusedPane::CommitFiles)
    });
    vcx.simulate_keystrokes("down");
    draw(vcx);
    app.read_with(vcx, |a, _| {
        assert_eq!(a.active_tab().unwrap().selected_commit_file_idx, 1);
    });
    click_sel(vcx, "lg-commit-diff");
    app.read_with(vcx, |a, _| {
        assert_eq!(a.focused_pane, FocusedPane::CommitDiff)
    });
    vcx.simulate_keystrokes("pagedown");
    draw(vcx);
    assert!(commit_diff_y(&app, vcx) < 0.0);
}
