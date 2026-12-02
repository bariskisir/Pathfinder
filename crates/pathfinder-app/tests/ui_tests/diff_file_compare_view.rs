use super::common::prelude::*;

pub fn verify_file_compare_view_and_toggles(
    app_entity: &Entity<PathFinderApp>,
    cx: &mut VisualTestContext,
) {
    // 5. Double-click `file-row-0` -> opens full-screen 2-pane Side-by-Side File Compare!
    let row0 = cx
        .debug_bounds("file-row-0")
        .expect("file-row-0 must exist for double-click");
    simulate_double_click(cx, row0.center());
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });

    assert!(
        cx.debug_bounds("file-compare-view").is_some(),
        "Double-clicking normal modified file must open full-screen FileCompare view"
    );
    app_entity.read_with(cx, |app, _| {
        match &app.active_tab().unwrap().special_view {
            ActiveSpecialView::FileCompare {
                path,
                current_change_idx,
                compact,
                word_wrap,
                ..
            } => {
                assert_eq!(path, "src/long_file.rs");
                assert_eq!(*current_change_idx, 0);
                assert!(!*compact, "File Compare must default to full file");
                assert!(*word_wrap);
            }
            other => panic!("expected ActiveSpecialView::FileCompare, got {other:?}"),
        }
        assert!(!app.formatted_window_title().contains("src/long_file.rs"));
    });

    // Click fc-next-change -> index 1; fc-prev-change -> index 0
    let fc_next = cx
        .debug_bounds("fc-next-change")
        .expect("fc-next-change must exist");
    cx.simulate_mouse_move(fc_next.center(), None, Default::default());
    cx.simulate_click(fc_next.center(), Default::default());
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    app_entity.read_with(cx, |app, _| {
        if let ActiveSpecialView::FileCompare {
            current_change_idx, ..
        } = &app.active_tab().unwrap().special_view
        {
            assert_eq!(
                *current_change_idx, 1,
                "fc-next-change must advance to change #1"
            );
        }
    });

    let fc_prev = cx
        .debug_bounds("fc-prev-change")
        .expect("fc-prev-change must exist");
    cx.simulate_mouse_move(fc_prev.center(), None, Default::default());
    cx.simulate_click(fc_prev.center(), Default::default());
    cx.run_until_parked();
    app_entity.read_with(cx, |app, _| {
        if let ActiveSpecialView::FileCompare {
            current_change_idx, ..
        } = &app.active_tab().unwrap().special_view
        {
            assert_eq!(
                *current_change_idx, 0,
                "fc-prev-change must return to change #0"
            );
        }
    });

    // Click fc-compact & fc-wrap toggles
    let fc_compact = cx
        .debug_bounds("fc-compact")
        .expect("fc-compact must exist");
    cx.simulate_mouse_move(fc_compact.center(), None, Default::default());
    cx.simulate_click(fc_compact.center(), Default::default());
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    app_entity.read_with(cx, |app, _| {
        if let ActiveSpecialView::FileCompare { compact, .. } =
            &app.active_tab().unwrap().special_view
        {
            assert!(*compact, "fc-compact must toggle compact to true");
        }
    });

    let fc_wrap = cx.debug_bounds("fc-wrap").expect("fc-wrap must exist");
    cx.simulate_mouse_move(fc_wrap.center(), None, Default::default());
    cx.simulate_click(fc_wrap.center(), Default::default());
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    app_entity.read_with(cx, |app, _| {
        if let ActiveSpecialView::FileCompare { word_wrap, .. } =
            &app.active_tab().unwrap().special_view
        {
            assert!(!*word_wrap, "fc-wrap must toggle word_wrap to false");
        }
    });

    // Click fc-close -> closes File Compare cleanly
    let fc_close = cx.debug_bounds("fc-close").expect("fc-close must exist");
    cx.simulate_mouse_move(fc_close.center(), None, Default::default());
    cx.simulate_click(fc_close.center(), Default::default());
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    app_entity.read_with(cx, |app, _| {
        assert!(matches!(
            app.active_tab().unwrap().special_view,
            ActiveSpecialView::None
        ));
    });

    // Also verify `diff-open-compare-btn` in Changes pane header opens File Compare
    let open_cmp = cx
        .debug_bounds("diff-open-compare-btn")
        .expect("diff-open-compare-btn must exist in Changes pane header");
    cx.simulate_mouse_move(open_cmp.center(), None, Default::default());
    cx.simulate_click(open_cmp.center(), Default::default());
    cx.run_until_parked();
    app_entity.read_with(cx, |app, _| {
        assert!(matches!(
            app.active_tab().unwrap().special_view,
            ActiveSpecialView::FileCompare { .. }
        ));
    });
}
