use super::common::*;
use crate::foundation::DiffViewMode;
use crate::state::FocusedPane;
use gpui_kit::{Focusable, Modifiers, TestAppContext};
use std::fs;

#[gpui_kit::test]
fn changes_find_navigates_matches_and_restores_focus(cx: &mut TestAppContext) {
    let (dir, repo) = create_repo_with_files(&["example.txt"]);
    fs::write(repo.root().join("example.txt"), "second line\nsecond again\n").unwrap();
    let (_cfg, app, mut vcx) = init_app(cx, Some(dir.path().to_path_buf()));
    app.update(&mut vcx, |a, cx| a.toggle_diff_view_mode(DiffViewMode::Split, cx));
    let mods = Modifiers::default();
    click_selector(&mut vcx, "file-row-0", mods);
    click_selector(&mut vcx, "changes-menu-btn", mods);
    click_selector(&mut vcx, "chm-find", mods);
    assert!(vcx.debug_bounds("ch-find-count").is_none());
    vcx.update(|w, cx| {
        assert!(app.read(cx).changes_find_input.read(cx).focus_handle(cx).is_focused(w));
    });
    vcx.simulate_input("missing");
    click_selector(&mut vcx, "ch-find-next", mods);
    let position = |vcx: &mut gpui_kit::VisualTestContext| app.update(vcx, |a, cx| a.changes_find_position(cx));
    assert_eq!(position(&mut vcx), Some((0, 0)));
    vcx.simulate_keystrokes(PRIMARY_A);
    vcx.simulate_input("SECOND");
    vcx.simulate_keystrokes("enter");
    vcx.run_until_parked();
    assert_eq!(position(&mut vcx), Some((1, 2)));
    vcx.simulate_keystrokes("shift-enter");
    vcx.run_until_parked();
    assert_eq!(position(&mut vcx), Some((2, 2)));
    click_selector(&mut vcx, "ch-find-next", mods);
    assert_eq!(position(&mut vcx), Some((1, 2)));
    app.update(&mut vcx, |a, cx| a.toggle_diff_view_mode(DiffViewMode::Unified, cx));
    assert_eq!(position(&mut vcx), Some((0, 3)));
    vcx.simulate_keystrokes("escape");
    vcx.run_until_parked();
    vcx.update(|w, cx| {
        let a = app.read(cx);
        assert!(!a.changes_find_open);
        assert_eq!(a.focused_pane, FocusedPane::Changes);
        assert!(a.focus_handle.is_focused(w));
        assert_eq!(a.active_tab().unwrap().selected_files, ["example.txt"]);
    });
}

#[gpui_kit::test]
fn changes_goto_rejects_zero_and_accepts_enter(cx: &mut TestAppContext) {
    let (dir, _repo) = create_repo_with_files(&["example.txt"]);
    let (_cfg, app, mut vcx) = init_app(cx, Some(dir.path().to_path_buf()));
    let mods = Modifiers::default();
    click_selector(&mut vcx, "file-row-0", mods);
    click_selector(&mut vcx, "changes-menu-btn", mods);
    click_selector(&mut vcx, "chm-goto-line", mods);
    vcx.simulate_input("0");
    click_selector(&mut vcx, "ch-goto-ok", mods);
    assert!(app.read_with(&vcx, |a, _| a.changes_goto_line_open));
    vcx.simulate_keystrokes(PRIMARY_A);
    vcx.simulate_input("1");
    vcx.simulate_keystrokes("enter");
    vcx.run_until_parked();
    vcx.update(|w, cx| {
        let a = app.read(cx);
        assert!(!a.changes_goto_line_open);
        assert!(a.focus_handle.is_focused(w));
    });
}
