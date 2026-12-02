use super::common::*;
use gpui_kit::{Modifiers, TestAppContext};
use pathfinder_app::state::ActiveModal;

#[gpui_kit::test]
fn test_working_tree_multiselect_and_bulk_actions(cx: &mut TestAppContext) {
    let files = ["a.txt", "b.txt", "c.txt", "d.txt", "e.txt"];
    let (repo_dir, _repo) = create_repo_with_files(&files);
    let (_cfg, app, mut vcx) = init_app(cx, Some(repo_dir.path().to_path_buf()));

    // 1. Plain click selects one file.
    click_selector(&mut vcx, "file-row-1", Modifiers::default());
    app.read_with(&vcx, |a, _| {
        assert_eq!(a.active_tab().unwrap().selected_files, vec!["b.txt"]);
    });

    // 2. Shift+click selects contiguous range [b.txt, c.txt, d.txt].
    let shift = Modifiers {
        shift: true,
        ..Default::default()
    };
    click_selector(&mut vcx, "file-row-3", shift);
    app.read_with(&vcx, |a, _| {
        assert_eq!(
            a.active_tab().unwrap().selected_files,
            vec!["b.txt", "c.txt", "d.txt"]
        );
    });

    // 3. Ctrl+click toggles individual files in and out.
    let ctrl = Modifiers {
        control: true,
        ..Default::default()
    };
    click_selector(&mut vcx, "file-row-0", ctrl);
    click_selector(&mut vcx, "file-row-2", ctrl);
    app.read_with(&vcx, |a, _| {
        assert_eq!(
            a.active_tab().unwrap().selected_files,
            vec!["b.txt", "d.txt", "a.txt"]
        );
    });

    // 4. Shift+Down extends selection; Shift+Up contracts back toward anchor.
    click_selector(&mut vcx, "file-row-1", Modifiers::default());
    vcx.simulate_keystrokes("shift-down");
    vcx.simulate_keystrokes("shift-down");
    draw(&mut vcx);
    app.read_with(&vcx, |a, _| {
        assert_eq!(
            a.active_tab().unwrap().selected_files,
            vec!["b.txt", "c.txt", "d.txt"]
        );
    });
    vcx.simulate_keystrokes("shift-up");
    draw(&mut vcx);
    app.read_with(&vcx, |a, _| {
        assert_eq!(
            a.active_tab().unwrap().selected_files,
            vec!["b.txt", "c.txt"]
        );
    });

    // 5. Ctrl+A selects all 5 files, and context menu Stage / Unstage / Discard acts on all.
    vcx.simulate_keystrokes(PRIMARY_A);
    draw(&mut vcx);
    app.read_with(&vcx, |a, _| {
        assert_eq!(
            a.active_tab().unwrap().selected_files,
            vec!["a.txt", "b.txt", "c.txt", "d.txt", "e.txt"]
        );
    });

    right_click_selector(&mut vcx, "file-row-0");
    app.read_with(&vcx, |a, _| {
        assert_eq!(a.active_tab().unwrap().selected_files.len(), 5);
    });
    click_selector(&mut vcx, "ctx-f-stg", Modifiers::default());
    app.read_with(&vcx, |a, _| {
        assert_eq!(a.active_tab().unwrap().status.staged_count(), 5);
    });

    click_selector(&mut vcx, "file-row-0", Modifiers::default());
    vcx.simulate_keystrokes(PRIMARY_A);
    draw(&mut vcx);
    right_click_selector(&mut vcx, "file-row-1");
    click_selector(&mut vcx, "ctx-f-ustg", Modifiers::default());
    app.read_with(&vcx, |a, _| {
        assert_eq!(a.active_tab().unwrap().status.staged_count(), 0);
        assert_eq!(a.active_tab().unwrap().status.unstaged_count(), 5);
    });

    // Multi-select Discard via context menu passes all selected files into DiscardConfirm.
    click_selector(&mut vcx, "file-row-0", Modifiers::default());
    vcx.simulate_keystrokes("shift-down");
    draw(&mut vcx);
    right_click_selector(&mut vcx, "file-row-1");
    click_selector(&mut vcx, "ctx-f-disc", Modifiers::default());
    app.read_with(&vcx, |a, _| {
        assert_eq!(
            a.modal,
            ActiveModal::DiscardConfirm {
                paths: vec!["a.txt".to_string(), "b.txt".to_string()]
            }
        );
    });
}

#[gpui_kit::test]
fn test_ctrl_a_does_not_steal_from_text_inputs(cx: &mut TestAppContext) {
    let (repo_dir, _repo) = create_repo_with_files(&["a.txt", "b.txt", "c.txt", "d.txt"]);
    let (_cfg, app, mut vcx) = init_app(cx, Some(repo_dir.path().to_path_buf()));

    click_selector(&mut vcx, "file-row-0", Modifiers::default());
    app.read_with(&vcx, |a, _| {
        assert_eq!(a.active_tab().unwrap().selected_files, vec!["a.txt"]);
    });

    // Focus file filter input, set text, press Ctrl+A and type -> replaces input text, not files.
    app.update_in(&mut vcx, |a, window, cx| {
        a.file_filter_input.update(cx, |s, cx| {
            s.set_value("abc", window, cx);
            s.focus(window, cx);
        });
    });
    draw(&mut vcx);
    vcx.simulate_keystrokes(PRIMARY_A);
    vcx.simulate_input("a");
    draw(&mut vcx);
    app.read_with(&vcx, |a, cx| {
        assert_eq!(a.file_filter_input.read(cx).value(), "a");
        assert_eq!(
            a.active_tab().unwrap().selected_files,
            vec!["a.txt"],
            "Ctrl+A inside file filter input must not trigger SelectAllFiles"
        );
    });

    // Enable the inline Commit pane, focus commit textarea, press Ctrl+A -> selects text, not files.
    app.update_in(&mut vcx, |a, window, cx| {
        a.settings.pane_visibility.commit = true;
        a.file_filter_input
            .update(cx, |s, cx| s.set_value("", window, cx));
        a.commit_message_input.update(cx, |s, cx| {
            s.set_value("draft message", window, cx);
            s.focus(window, cx);
        });
        cx.notify();
    });
    draw(&mut vcx);
    vcx.simulate_keystrokes(PRIMARY_A);
    vcx.simulate_input("new");
    draw(&mut vcx);
    app.read_with(&vcx, |a, cx| {
        assert_eq!(
            a.active_tab().unwrap().selected_files,
            vec!["a.txt"],
            "Ctrl+A inside commit textarea must not select all Working Tree files"
        );
        assert_eq!(a.commit_message_input.read(cx).value(), "new");
    });
}
