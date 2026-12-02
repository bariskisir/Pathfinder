use super::common::*;
use gpui_kit::{Modifiers, TestAppContext, px};
use pathfinder_app::state::{ActiveModal, TopMenu};
use pathfinder_core::Perspective;

#[gpui_kit::test]
fn test_commit_details_popup_opens_full_window_and_closes(cx: &mut TestAppContext) {
    let (repo_dir, _repo) = create_repo_with_files(&["a.txt", "b.txt"]);
    let (_cfg, app, mut vcx) = init_app(cx, Some(repo_dir.path().to_path_buf()));

    let viewport = vcx.update(|window, _| window.viewport_size());
    double_click_selector(&mut vcx, "jrn-0");

    app.read_with(&vcx, |a, _| {
        assert!(matches!(a.modal, ActiveModal::CommitInspector { .. }));
    });
    let popup = bounds_of(&mut vcx, "commit-inspector-popup");
    assert!(
        (f32::from(popup.size.width) - f32::from(viewport.width)).abs() <= 2.0,
        "commit details popup width {:?} must match viewport width {:?}",
        popup.size.width,
        viewport.width
    );
    assert!(
        (f32::from(popup.size.height) - f32::from(viewport.height)).abs() <= 2.0,
        "commit details popup height {:?} must match viewport height {:?}",
        popup.size.height,
        viewport.height
    );

    // Close via its own close button (X), then reopen from Log Graph and close via footer Close.
    click_selector(&mut vcx, "modal-close-x", Modifiers::default());
    app.read_with(&vcx, |a, _| {
        assert_eq!(a.modal, ActiveModal::None);
    });

    app.update(&mut vcx, |a, cx| {
        a.set_perspective(Perspective::LogGraph, cx);
    });
    vcx.run_until_parked();
    draw(&mut vcx);

    double_click_selector(&mut vcx, "lg-row-0");
    assert!(vcx.debug_bounds("commit-inspector-popup").is_some());
    click_selector(&mut vcx, "ci-close", Modifiers::default());
    app.read_with(&vcx, |a, _| {
        assert_eq!(a.modal, ActiveModal::None);
    });
}

#[gpui_kit::test]
fn test_modal_overlay_blocks_scroll_hover_clicks_and_keyboard(cx: &mut TestAppContext) {
    let names: Vec<String> = (0..45).map(|i| format!("file_{i:02}.txt")).collect();
    let refs: Vec<&str> = names.iter().map(String::as_str).collect();
    let (repo_dir, _repo) = create_repo_with_files(&refs);
    let (_cfg, app, mut vcx) = init_app(cx, Some(repo_dir.path().to_path_buf()));

    click_selector(&mut vcx, "file-row-0", Modifiers::default());
    let files_pos = bounds_of(&mut vcx, "pane-files").center();
    let row1_pos = bounds_of(&mut vcx, "file-row-1").center();
    let edit_menu_pos = bounds_of(&mut vcx, "menu-btn-Edit").center();

    // Focus a background text input and open a top menu, then open a modal on top.
    app.update_in(&mut vcx, |a, window, cx| {
        a.file_filter_input.update(cx, |s, cx| s.focus(window, cx));
        a.open_menu = Some(TopMenu::Repository);
        a.modal = ActiveModal::AboutDialog;
        cx.notify();
    });
    draw(&mut vcx);
    assert!(vcx.debug_bounds("modal-backdrop").is_some());

    // 1. Mouse wheel over the underlying files list must NOT scroll it.
    scroll_at(&mut vcx, files_pos, -240.0);
    app.read_with(&vcx, |a, _| {
        let offset = a
            .active_tab()
            .unwrap()
            .files_scroll_handle
            .base_handle()
            .offset();
        assert_eq!(
            offset.y,
            px(0.0),
            "files list must not scroll behind open modal"
        );
    });

    // 2. Hovering over the underlying menu bar must NOT trigger hover-switching.
    vcx.simulate_mouse_move(edit_menu_pos, None, Modifiers::default());
    draw(&mut vcx);
    app.read_with(&vcx, |a, _| {
        assert_eq!(a.open_menu, Some(TopMenu::Repository));
    });

    // 3. Right-click over an underlying file row must NOT select it or open a context menu.
    right_click_point(&mut vcx, row1_pos);
    app.read_with(&vcx, |a, _| {
        assert!(a.context_menu.is_none());
        assert_eq!(a.active_tab().unwrap().selected_files, vec!["file_00.txt"]);
    });

    // 4. Keyboard actions & typing must NOT reach the workspace or background input underneath.
    vcx.simulate_keystrokes("down");
    vcx.simulate_keystrokes("shift-down");
    vcx.simulate_keystrokes(PRIMARY_A);
    vcx.simulate_keystrokes("alt-3");
    vcx.simulate_input("leak");
    draw(&mut vcx);
    app.read_with(&vcx, |a, cx| {
        assert_eq!(a.modal, ActiveModal::AboutDialog);
        assert_eq!(a.perspective, Perspective::WorkingTree);
        assert_eq!(a.active_tab().unwrap().selected_files, vec!["file_00.txt"]);
        assert_eq!(a.file_filter_input.read(cx).value(), "");
    });

    // 5. Escape closes the modal; afterwards wheel scrolling works normally again.
    vcx.simulate_keystrokes("escape");
    draw(&mut vcx);
    app.read_with(&vcx, |a, _| {
        assert_eq!(a.modal, ActiveModal::None);
    });
    scroll_at(&mut vcx, files_pos, -240.0);
    app.read_with(&vcx, |a, _| {
        let offset = a
            .active_tab()
            .unwrap()
            .files_scroll_handle
            .base_handle()
            .offset();
        assert!(
            offset.y < px(0.0),
            "files list must scroll once modal is closed"
        );
    });

    // 6. Inputs inside a modal remain interactive while workspace shortcuts stay blocked.
    app.update_in(&mut vcx, |a, window, cx| {
        a.open_modal_with_defaults(
            ActiveModal::CreateBranch,
            ("Name", ""),
            ("Start", "HEAD"),
            ("", ""),
            window,
            cx,
        );
        a.modal_input_1.update(cx, |s, cx| s.focus(window, cx));
    });
    draw(&mut vcx);
    vcx.simulate_input("topic");
    vcx.simulate_keystrokes(PRIMARY_A);
    draw(&mut vcx);
    app.read_with(&vcx, |a, cx| {
        assert_eq!(a.modal_input_1.read(cx).value(), "topic");
        assert_eq!(a.active_tab().unwrap().selected_files, vec!["file_00.txt"]);
    });
}
