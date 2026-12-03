use super::common::prelude::*;

pub fn verify_resolutions_and_save(
    app_entity: &Entity<PathFinderApp>,
    repo: &GitRepository,
    cx: &mut VisualTestContext,
) {
    // Helper to inspect resolutions of both blocks
    let resolutions = |cx: &mut gpui_kit::VisualTestContext| -> Vec<ConflictResolution> {
        app_entity.read_with(cx, |app, _| {
            if let ActiveSpecialView::ConflictSolver(doc) = &app.active_tab().unwrap().special_view
            {
                doc.blocks
                    .iter()
                    .filter_map(|b| match b {
                        ConflictBlock::Conflict { resolution, .. } => Some(resolution.clone()),
                        _ => None,
                    })
                    .collect()
            } else {
                panic!("expected ConflictSolver view");
            }
        })
    };

    // Test bulk `cs-all-ours`, `cs-all-theirs`, `cs-all-both`
    for (btn_id, expected) in [
        ("cs-all-ours", ConflictResolution::Ours),
        ("cs-all-theirs", ConflictResolution::Theirs),
        ("cs-all-both", ConflictResolution::BothOursFirst),
    ] {
        cx.update(|window, cx| {
            window.draw(cx).clear(cx);
        });
        let b = cx
            .debug_bounds(btn_id)
            .unwrap_or_else(|| panic!("{btn_id} must exist"));
        cx.simulate_mouse_move(b.center(), None, Default::default());
        cx.simulate_click(b.center(), Default::default());
        cx.run_until_parked();
        assert_eq!(resolutions(cx), vec![expected.clone(), expected]);
    }

    // Test Word Wrap toggle (`cs-wrap`)
    let cs_wrap = cx.debug_bounds("cs-wrap").expect("cs-wrap must exist");
    cx.simulate_mouse_move(cs_wrap.center(), None, Default::default());
    cx.simulate_click(cs_wrap.center(), Default::default());
    cx.run_until_parked();
    assert!(app_entity.read_with(cx, |app, _| !app.settings.diff_word_wrap));
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });

    // Test inline 3-pane gutter buttons (`»` Ours, `×` Clear, `«` Theirs) on block 0
    for (gid, expected) in [
        ("cs-gutter-clear-l-0", ConflictResolution::Unresolved),
        ("cs-gutter-ours-0", ConflictResolution::Ours),
        ("cs-gutter-theirs-0", ConflictResolution::Theirs),
    ] {
        cx.update(|window, cx| {
            window.draw(cx).clear(cx);
        });
        let g = cx
            .debug_bounds(gid)
            .unwrap_or_else(|| panic!("{gid} must exist"));
        cx.simulate_mouse_move(g.center(), None, Default::default());
        cx.simulate_click(g.center(), Default::default());
        cx.run_until_parked();
        assert_eq!(resolutions(cx)[0], expected);
    }

    // Test per-block Reset + individual resolution: block 0 = Ours (`cs-o-0`), block 1 = Theirs (`cs-t-1`)
    let reset0 = cx
        .debug_bounds("cs-reset-0")
        .expect("cs-reset-0 must exist");
    cx.simulate_mouse_move(reset0.center(), None, Default::default());
    cx.simulate_click(reset0.center(), Default::default());
    cx.run_until_parked();
    assert_eq!(resolutions(cx)[0], ConflictResolution::Unresolved);

    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    let o0 = cx.debug_bounds("cs-o-0").expect("cs-o-0 must exist");
    cx.simulate_mouse_move(o0.center(), None, Default::default());
    cx.simulate_click(o0.center(), Default::default());
    cx.run_until_parked();

    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    let t1 = cx.debug_bounds("cs-t-1").expect("cs-t-1 must exist");
    cx.simulate_mouse_move(t1.center(), None, Default::default());
    cx.simulate_click(t1.center(), Default::default());
    cx.run_until_parked();
    assert_eq!(
        resolutions(cx),
        vec![ConflictResolution::Ours, ConflictResolution::Theirs]
    );

    // Click `cs-save-resolved` -> writes merged file, stages cleanly, closes Conflict Solver!
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    let save_btn = cx
        .debug_bounds("cs-save-resolved")
        .expect("cs-save-resolved must exist");
    cx.simulate_mouse_move(save_btn.center(), None, Default::default());
    cx.simulate_click(save_btn.center(), Default::default());
    cx.run_until_parked();

    app_entity.read_with(cx, |app, _| {
        let tab = app.active_tab().unwrap();
        assert!(matches!(tab.special_view, ActiveSpecialView::None));
        assert_eq!(tab.status.conflict_count(), 0);
        assert!(tab.status.staged_count() >= 1);
    });
    let saved = fs::read_to_string(repo.root().join("src/conflict.rs"))
        .unwrap()
        .replace("\r\n", "\n");
    assert!(saved.contains("block_a = ours"));
    assert!(saved.contains("block_b = theirs"));
    assert!(!saved.contains("<<<<<<<"));
}
