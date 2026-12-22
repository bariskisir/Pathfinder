use super::common::*;
use gpui_kit::{Modifiers, TestAppContext, point, px};
use pathfinder_app::state::{ActiveModal, ActiveSpecialView, ContextMenuTarget};
use pathfinder_core::Perspective;
use pathfinder_git::StashSaveOptions;
use std::fs;

#[gpui_kit::test]
fn test_no_inline_row_buttons_and_actions_reachable_via_context_menus(cx: &mut TestAppContext) {
    let (repo_dir, repo) = create_repo_with_files(&["a.txt", "b.txt"]);
    // Save one stash so the Stashes tab has a real entry, then re-dirty a.txt.
    repo.save_stash(&StashSaveOptions {
        message: Some("saved work".to_string()),
        include_untracked: false,
        keep_index: false,
        paths: vec!["a.txt".to_string()],
    })
    .unwrap();
    fs::write(repo.root().join("a.txt"), "dirty again\n").unwrap();

    let (_cfg, app, mut vcx) = init_app(cx, Some(repo_dir.path().to_path_buf()));

    // 1. Working Tree file row: clicking near the right edge where the old Action column
    //    lived must NOT stage the file or open file history.
    let row0 = bounds_of(&mut vcx, "file-row-0");
    let right_edge = point(row0.right() - px(24.0), row0.center().y);
    click_point(&mut vcx, right_edge, Modifiers::default());
    app.read_with(&vcx, |a, _| {
        let tab = a.active_tab().unwrap();
        assert_eq!(tab.status.staged_count(), 0);
        assert!(matches!(tab.special_view, ActiveSpecialView::None));
    });

    // Right-click on file-row-0 exposes Stage and File History in context menu.
    right_click_selector(&mut vcx, "file-row-0");
    assert!(vcx.debug_bounds("ctx-f-stg").is_some());
    assert!(vcx.debug_bounds("ctx-f-hist").is_some());
    click_selector(&mut vcx, "ctx-f-stg", Modifiers::default());
    app.read_with(&vcx, |a, _| {
        assert_eq!(a.active_tab().unwrap().status.staged_count(), 1);
    });

    // 2. Journal rows: compact single-line (message + short id only, no author or buttons),
    //    height does not expand when selected, and right-click exposes all commit actions.
    let jrn0_unselected = bounds_of(&mut vcx, "jrn-0");
    click_selector(&mut vcx, "jrn-0", Modifiers::default());
    let jrn0_selected = bounds_of(&mut vcx, "jrn-0");
    assert!(
        f32::from(jrn0_selected.size.height) <= 32.0,
        "journal row must remain single-line without author or inline actions, got {:?}",
        jrn0_selected.size.height
    );
    assert!(
        (f32::from(jrn0_selected.size.height) - f32::from(jrn0_unselected.size.height)).abs() < 1.0,
        "selecting a journal row must not expand it with inline buttons"
    );

    right_click_selector(&mut vcx, "jrn-0");
    app.read_with(&vcx, |a, _| {
        assert!(matches!(
            a.context_menu.as_ref().map(|m| &m.target),
            Some(ContextMenuTarget::Commit { .. })
        ));
    });
    for id in [
        "ctx-cm-log",
        "ctx-cm-cp",
        "ctx-cm-rv",
        "ctx-cm-rst",
        "ctx-cm-rst-adv",
        "ctx-cm-ir",
    ] {
        assert!(
            vcx.debug_bounds(id).is_some(),
            "journal commit context menu must contain `{id}`"
        );
    }
    vcx.simulate_keystrokes("escape");
    draw(&mut vcx);

    // 3. Stashes tab: stash rows have no inline Diff/Apply/Pop/Drop buttons; right-click has them.
    click_selector(&mut vcx, "rl-stashes", Modifiers::default());
    let st0 = bounds_of(&mut vcx, "st-0");
    assert!(
        f32::from(st0.size.height) <= 52.0,
        "stash row must not carry an inline action button bar, got {:?}",
        st0.size.height
    );
    click_point(
        &mut vcx,
        point(st0.right() - px(12.0), st0.bottom() - px(6.0)),
        Modifiers::default(),
    );
    app.read_with(&vcx, |a, _| {
        assert_eq!(a.modal, ActiveModal::None);
    });
    right_click_selector(&mut vcx, "st-0");
    for id in ["ctx-st-df", "ctx-st-ap", "ctx-st-po", "ctx-st-dr"] {
        assert!(
            vcx.debug_bounds(id).is_some(),
            "stash context menu must contain `{id}`"
        );
    }
    vcx.simulate_keystrokes("escape");
    draw(&mut vcx);

    // 4. Log Graph commit rows: selecting a row adds no inline buttons on the right edge;
    //    all actions (Checkout, Cherry-Pick, Revert, Reset, Note, Rebase -i) live in right-click.
    app.update(&mut vcx, |a, cx| {
        a.set_perspective(Perspective::LogGraph, cx);
    });
    vcx.run_until_parked();
    draw(&mut vcx);

    click_selector(&mut vcx, "lg-row-0", Modifiers::default());
    let lg0 = bounds_of(&mut vcx, "lg-row-0");
    let lg0_author = bounds_of(&mut vcx, "lg-row-0-author");
    let lg0_date = bounds_of(&mut vcx, "lg-row-0-date");
    click_point(
        &mut vcx,
        point(lg0.right() - px(24.0), lg0.center().y),
        Modifiers::default(),
    );
    app.read_with(&vcx, |a, _| {
        assert_eq!(a.modal, ActiveModal::None);
        assert!(matches!(
            a.active_tab().unwrap().special_view,
            ActiveSpecialView::None
        ));
    });

    right_click_selector(&mut vcx, "lg-row-0");
    for id in [
        "ctx-cm-log",
        "ctx-cm-cp",
        "ctx-cm-rv",
        "ctx-cm-rst",
        "ctx-cm-rst-adv",
        "ctx-cm-ir",
    ] {
        assert!(
            vcx.debug_bounds(id).is_some(),
            "log graph commit context menu must contain `{id}`"
        );
    }
    click_selector(&mut vcx, "ctx-cm-cp", Modifiers::default());
    app.read_with(&vcx, |a, _| {
        assert!(matches!(a.modal, ActiveModal::CherryPickOptions { .. }));
    });
    vcx.simulate_keystrokes("escape");
    draw(&mut vcx);

    // 5. Workflow rows: no inline buttons, right-click opens Commit context menu.
    app.update(&mut vcx, |a, cx| {
        a.set_perspective(Perspective::Workflow, cx);
    });
    vcx.run_until_parked();
    draw(&mut vcx);

    let wf0 = bounds_of(&mut vcx, "wf-row-0");
    let wf0_author = bounds_of(&mut vcx, "wf-row-0-author");
    let wf0_date = bounds_of(&mut vcx, "wf-row-0-date");
    assert!(
        (f32::from(wf0.size.height) - f32::from(lg0.size.height)).abs() < 0.5,
        "workflow row height {:?} must match log graph row height {:?}",
        wf0.size.height,
        lg0.size.height
    );
    assert!(
        f32::from(wf0_date.size.height) <= f32::from(wf0.size.height)
            && (f32::from(wf0_date.size.height) - f32::from(lg0_date.size.height)).abs() < 1.0,
        "workflow date must stay single-line matching log graph: wf={:?}, lg={:?}",
        wf0_date.size.height,
        lg0_date.size.height
    );
    assert!(
        wf0_date.top() >= wf0.top() && wf0_date.bottom() <= wf0.bottom(),
        "workflow date {:?} must stay vertically within row {:?}",
        wf0_date,
        wf0
    );
    assert!(
        wf0_author.right() <= wf0_date.left()
            && (f32::from(wf0_author.size.width) - 16.0).abs() < 1.0
            && (f32::from(wf0_author.size.height) - 16.0).abs() < 1.0
            && (f32::from(wf0_author.size.width) - f32::from(lg0_author.size.width)).abs() < 1.0,
        "workflow author monogram {:?} must sit left of date {:?} and match log graph {:?}",
        wf0_author,
        wf0_date,
        lg0_author
    );
    click_point(
        &mut vcx,
        point(wf0.right() - px(24.0), wf0.center().y),
        Modifiers::default(),
    );
    app.read_with(&vcx, |a, _| {
        assert_eq!(a.modal, ActiveModal::None);
    });
    right_click_selector(&mut vcx, "wf-row-0");
    assert!(vcx.debug_bounds("ctx-cm-ir").is_some());
}
