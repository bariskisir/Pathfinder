use super::common::prelude::*;

pub fn verify_stashes_log_and_workflow_nav(
    app_entity: &Entity<PathFinderApp>,
    cx: &mut VisualTestContext,
) {
    // Switch to Stashes tab -> click st-0 -> Down advances previewing_stash
    let st_tab = cx
        .debug_bounds("rl-stashes")
        .expect("rl-stashes tab bounds must exist");
    cx.simulate_mouse_move(st_tab.center(), None, Default::default());
    cx.simulate_click(st_tab.center(), Default::default());
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    let st0 = cx
        .debug_bounds("st-0")
        .expect("st-0 stash row bounds must exist");
    cx.simulate_mouse_move(st0.center(), None, Default::default());
    cx.simulate_click(st0.center(), Default::default());
    cx.run_until_parked();
    app_entity.read_with(cx, |app, _| {
        assert_eq!(
            app.active_tab().unwrap().right_lower_tab,
            RightLowerTab::Stashes
        );
        assert_eq!(
            app.active_tab().unwrap().previewing_stash.as_deref(),
            Some("stash@{0}")
        );
    });
    cx.simulate_keystrokes("down");
    cx.run_until_parked();
    app_entity.read_with(cx, |app, _| {
        assert_eq!(
            app.active_tab().unwrap().previewing_stash.as_deref(),
            Some("stash@{1}"),
            "Down arrow in Stashes tab must advance stash preview"
        );
    });

    // 5. Log Graph perspective: click lg-row-0 -> Down updates commit + details -> Enter opens Inspector
    app_entity.update(cx, |app, cx| {
        app.set_perspective(Perspective::LogGraph, cx);
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    let lg0 = cx
        .debug_bounds("lg-row-0")
        .expect("lg-row-0 bounds must exist in LogGraph");
    cx.simulate_mouse_move(lg0.center(), None, Default::default());
    cx.simulate_click(lg0.center(), Default::default());
    cx.run_until_parked();
    let lg_h0 = app_entity.read_with(cx, |app, _| {
        assert_eq!(app.focused_pane, FocusedPane::LogGraph);
        app.active_tab().unwrap().selected_commit_hash.clone()
    });
    cx.simulate_keystrokes("down");
    cx.run_until_parked();
    let lg_h1 = app_entity.read_with(cx, |app, _| {
        let tab = app.active_tab().unwrap();
        assert!(!tab.selected_commit_files.is_empty());
        tab.selected_commit_hash.clone()
    });
    assert_ne!(
        lg_h0, lg_h1,
        "Down arrow in LogGraph must select next commit"
    );
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    app_entity.read_with(cx, |app, _| {
        assert!(matches!(app.modal, ActiveModal::CommitInspector { .. }));
    });
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();

    // 6. Workflow Graph perspective: click wf-wt-row -> Down moves to commit 0 -> Down to commit 1 -> Up back to WT
    app_entity.update(cx, |app, cx| {
        app.set_perspective(Perspective::Workflow, cx);
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    let wt_row = cx
        .debug_bounds("wf-wt-row")
        .expect("wf-wt-row bounds must exist in Workflow");
    cx.simulate_mouse_move(wt_row.center(), None, Default::default());
    cx.simulate_click(wt_row.center(), Default::default());
    cx.run_until_parked();
    app_entity.read_with(cx, |app, _| {
        assert_eq!(app.focused_pane, FocusedPane::WorkflowGraph);
        assert!(app.active_tab().unwrap().workflow_show_working_tree);
    });
    cx.simulate_keystrokes("down");
    cx.run_until_parked();
    let wf_c0 = app_entity.read_with(cx, |app, _| {
        let tab = app.active_tab().unwrap();
        assert!(!tab.workflow_show_working_tree);
        tab.selected_commit_hash.clone()
    });
    cx.simulate_keystrokes("down");
    cx.run_until_parked();
    let wf_c1 = app_entity.read_with(cx, |app, _| {
        app.active_tab().unwrap().selected_commit_hash.clone()
    });
    assert_ne!(
        wf_c0, wf_c1,
        "Second Down arrow in Workflow must advance to commit #1"
    );
    cx.simulate_keystrokes("up");
    cx.run_until_parked();
    cx.simulate_keystrokes("up");
    cx.run_until_parked();
    app_entity.read_with(cx, |app, _| {
        assert!(
            app.active_tab().unwrap().workflow_show_working_tree,
            "Two Up arrows in Workflow must return to Local Changes row 0"
        );
    });
}
