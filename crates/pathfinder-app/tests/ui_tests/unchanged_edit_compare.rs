use super::common::prelude::*;

fn click_sel(vcx: &mut VisualTestContext, sel: &'static str) {
    vcx.run_until_parked();
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });
    let pos = vcx
        .debug_bounds(sel)
        .unwrap_or_else(|| panic!("expected debug_bounds `{sel}`"))
        .center();
    vcx.simulate_mouse_move(pos, None, Default::default());
    vcx.simulate_click(pos, Default::default());
    vcx.run_until_parked();
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });
}

#[gpui_kit::test]
fn test_v030_unchanged_file_double_click_edits_right_pane_and_saves(cx: &mut TestAppContext) {
    assert_eq!(APP_VERSION, env!("CARGO_PKG_VERSION"));
    let (repo_dir, repo) = create_temp_git_repo();
    let settings_dir = TempDir::new().unwrap();
    let settings_path = settings_dir.path().join("settings.json");

    cx.update(|cx| {
        gpui_kit::init(cx);
        pathfinder_app::actions::bind_shortcuts(cx);
    });
    let (app, vcx) = cx.add_window_view(|window, cx| {
        let mut settings = AppSettings::default();
        settings.updates.auto_check_on_startup = false;
        settings.file_filters.show_unchanged = true;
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

    app.read_with(vcx, |a, _| {
        assert!(
            a.formatted_window_title()
                .contains(&format!("Pathfinder v{APP_VERSION}"))
        );
    });

    // Double-click unchanged `src/main.rs` -> opens File Compare with editable right pane!
    let row0 = vcx.debug_bounds("file-row-0").expect("unchanged row 0");
    simulate_double_click(vcx, row0.center());
    vcx.run_until_parked();
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });

    assert!(vcx.debug_bounds("file-compare-edit-body").is_some());
    assert!(vcx.debug_bounds("fc-right-editor").is_some());
    assert!(vcx.debug_bounds("fc-save-right").is_some());
    app.read_with(vcx, |a, cx| {
        assert!(matches!(
            a.active_tab().unwrap().special_view,
            ActiveSpecialView::FileCompare {
                editing_right: true,
                ..
            }
        ));
        assert_eq!(a.code_editor_input.read(cx).value(), "fn main() {}\n");
    });

    // Edit right pane and click Save -> writes to disk & marks file Modified in Git status
    let updated = "fn main() {\n    println!(\"edited unchanged\");\n}\n";
    app.update_in(vcx, |a, w, cx| {
        a.code_editor_input
            .update(cx, |s, cx| s.set_value(updated, w, cx));
    });
    click_sel(vcx, "fc-save-right");

    assert_eq!(
        fs::read_to_string(repo.root().join("src/main.rs")).unwrap(),
        updated
    );
    app.read_with(vcx, |a, _| {
        assert!(a.active_tab().unwrap().status.unstaged_count() >= 1);
    });

    // Toggle back to Compare mode -> renders diff view with overview ruler
    click_sel(vcx, "fc-toggle-edit");
    assert!(vcx.debug_bounds("file-compare-overview-ruler").is_some());
}
