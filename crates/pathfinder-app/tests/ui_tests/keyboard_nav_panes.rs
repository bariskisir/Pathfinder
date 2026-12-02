use super::common::prelude::*;

pub fn verify_file_enter_input_branches_journal(
    app_entity: &Entity<PathFinderApp>,
    first_file: &str,
    cx: &mut VisualTestContext,
) {
    // Enter on normal file -> opens full-screen File Compare; Escape closes it
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    app_entity.read_with(cx, |app, _| {
        assert!(
            matches!(
                app.active_tab().unwrap().special_view,
                ActiveSpecialView::FileCompare { .. }
            ),
            "Enter on normal file in Files pane must open ActiveSpecialView::FileCompare"
        );
    });
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    app_entity.read_with(cx, |app, _| {
        assert!(
            matches!(
                app.active_tab().unwrap().special_view,
                ActiveSpecialView::None
            ),
            "Escape must close ActiveSpecialView::FileCompare"
        );
    });

    // F4 shortcut on selected file -> opens File Compare; Escape closes it
    cx.simulate_keystrokes("f4");
    cx.run_until_parked();
    app_entity.read_with(cx, |app, _| {
        assert!(
            matches!(
                app.active_tab().unwrap().special_view,
                ActiveSpecialView::FileCompare { .. }
            ),
            "F4 with file selected must open FileCompare"
        );
    });
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();

    // 2. Input isolation: when filter Input is focused, Down arrow MUST NOT change file selection
    app_entity.update_in(cx, |app, window, cx| {
        app.file_filter_input
            .update(cx, |inp, cx| inp.focus(window, cx));
    });
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    cx.simulate_keystrokes("down");
    cx.run_until_parked();
    app_entity.read_with(cx, |app, _| {
        assert_eq!(
            app.active_tab().unwrap().selected_files[0],
            first_file,
            "Down arrow while text Input is focused must not hijack list navigation"
        );
    });

    // 3. Branches & Tags pane: Local tab active by default; click lbr-0 -> Down advances local branches;
    //    switch to Tags tab -> Down/Home selects tag; switch back to Local -> Enter checks out
    let lbr0 = cx
        .debug_bounds("lbr-0")
        .expect("lbr-0 (first local branch row) bounds must exist");
    assert!(
        cx.debug_bounds("tag-0").is_none(),
        "Tags must remain closed while Local tab is active by default"
    );
    cx.simulate_mouse_move(lbr0.center(), None, Default::default());
    cx.simulate_click(lbr0.center(), Default::default());
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    let br0 = app_entity.read_with(cx, |app, _| {
        assert_eq!(app.focused_pane, FocusedPane::Branches);
        app.active_tab().unwrap().selected_branch.clone()
    });
    cx.simulate_keystrokes("down");
    cx.run_until_parked();
    let br1 = app_entity.read_with(cx, |app, _| {
        app.active_tab().unwrap().selected_branch.clone()
    });
    assert_ne!(
        br0, br1,
        "Down arrow in Branches pane must advance selected branch"
    );

    // Switch to Tags tab -> v1.0.0 becomes visible and selectable via keyboard
    let tags_tab = cx
        .debug_bounds("br-tab-tags")
        .expect("br-tab-tags bounds must exist");
    cx.simulate_mouse_move(tags_tab.center(), None, Default::default());
    cx.simulate_click(tags_tab.center(), Default::default());
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    cx.simulate_keystrokes("down");
    cx.run_until_parked();
    app_entity.read_with(cx, |app, _| {
        assert_eq!(
            app.active_tab().unwrap().selected_tag.as_deref(),
            Some("v1.0.0"),
            "Down arrow on Tags tab must select tag v1.0.0"
        );
    });

    // Switch back to Local tab, move to first local branch (`alpha-branch`), and press Enter to check it out!
    let local_tab = cx
        .debug_bounds("br-tab-local")
        .expect("br-tab-local bounds must exist");
    cx.simulate_mouse_move(local_tab.center(), None, Default::default());
    cx.simulate_click(local_tab.center(), Default::default());
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    cx.simulate_keystrokes("home");
    cx.run_until_parked();
    app_entity.read_with(cx, |app, _| {
        assert_eq!(
            app.active_tab().unwrap().selected_branch.as_deref(),
            Some("alpha-branch")
        );
    });
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    app_entity.read_with(cx, |app, _| {
        assert_eq!(
            app.active_tab().unwrap().status.branch.head_name.as_deref(),
            Some("alpha-branch"),
            "Enter on selected local branch must check it out"
        );
    });

    // 4. Journal & Stashes pane: click jrn-0 -> Down advances selected commit; Enter opens CommitInspector
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    let jrn0 = cx
        .debug_bounds("jrn-0")
        .expect("jrn-0 bounds must exist in History/Journal pane");
    cx.simulate_mouse_move(jrn0.center(), None, Default::default());
    cx.simulate_click(jrn0.center(), Default::default());
    cx.run_until_parked();
    let j_hash0 = app_entity.read_with(cx, |app, _| {
        assert_eq!(app.focused_pane, FocusedPane::Journal);
        app.active_tab().unwrap().selected_commit_hash.clone()
    });
    cx.simulate_keystrokes("down");
    cx.run_until_parked();
    let j_hash1 = app_entity.read_with(cx, |app, _| {
        let tab = app.active_tab().unwrap();
        assert!(!tab.selected_commit_files.is_empty());
        tab.selected_commit_hash.clone()
    });
    assert_ne!(
        j_hash0, j_hash1,
        "Down arrow in Journal must advance selected commit"
    );
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    app_entity.read_with(cx, |app, _| {
        assert!(
            matches!(app.modal, ActiveModal::CommitInspector { .. }),
            "Enter in Journal must open CommitInspector"
        );
    });
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
}
