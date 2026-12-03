use super::common::prelude::*;
use pathfinder_app::state::GutterHoverActionKind;
use pathfinder_core::DiffViewMode;

fn draw(vcx: &mut VisualTestContext) {
    vcx.run_until_parked();
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });
}

fn hover_sel(vcx: &mut VisualTestContext, sel: &'static str) {
    draw(vcx);
    let pos = vcx
        .debug_bounds(sel)
        .unwrap_or_else(|| panic!("missing debug_bounds `{sel}`"))
        .center();
    vcx.simulate_mouse_move(pos, None, Default::default());
    draw(vcx);
}

#[gpui_kit::test]
fn test_modified_file_compare_click_to_edit_and_gutter_hover_preview(cx: &mut TestAppContext) {
    let (repo_dir, repo) = create_temp_git_repo();
    let mut lines: Vec<String> = (1..=40).map(|i| format!("let v{i} = {i};")).collect();
    fs::write(
        repo.root().join("src/edit_me.rs"),
        format!("{}\n", lines.join("\n")),
    )
    .unwrap();
    repo.stage_files(&["src/edit_me.rs".into()]).unwrap();
    repo.commit(&CommitOptions {
        message: "seed edit_me".into(),
        ..Default::default()
    })
    .unwrap();

    // Modify line 12 and insert a pure-addition block at line 20.
    lines[11] = "let v12 = 1200;".into();
    lines.insert(19, "let added_a = 1;".into());
    lines.insert(20, "let added_b = 2;".into());
    fs::write(
        repo.root().join("src/edit_me.rs"),
        format!("{}\n", lines.join("\n")),
    )
    .unwrap();

    let settings_dir = TempDir::new().unwrap();
    let settings_path = settings_dir.path().join("settings.json");
    cx.update(|cx| {
        gpui_kit::init(cx);
        pathfinder_app::actions::bind_shortcuts(cx);
    });
    let (app, vcx) = cx.add_window_view(|window, cx| {
        let mut settings = AppSettings::default();
        settings.updates.auto_check_on_startup = false;
        settings.diff_mode = DiffViewMode::Split;
        PathFinderApp::new(
            settings,
            settings_path,
            Some(repo_dir.path().to_path_buf()),
            window,
            cx,
        )
    });
    draw(vcx);

    // 1. Hover `«` in Changes Split View -> highlights block 0 & shows live hover preview pill!
    hover_sel(vcx, "ch-gutter-stage-0");
    app.read_with(vcx, |a, _| {
        let h = a.hovered_gutter_block.as_ref().expect("hover state set");
        assert_eq!(h.prefix, "ch");
        assert_eq!(h.block_id, 0);
        assert_eq!(h.action, GutterHoverActionKind::StageToLeft);
    });
    assert!(
        vcx.debug_bounds("ch-gutter-hover-hint").is_some(),
        "Changes header must show live hover preview pill"
    );

    // 2. Double-click modified file -> opens File Compare with Editable badge & hover previews.
    let row0 = vcx.debug_bounds("file-row-0").expect("file-row-0");
    simulate_double_click(vcx, row0.center());
    draw(vcx);
    draw(vcx);
    assert!(vcx.debug_bounds("fc-editable-badge").is_some());

    // Hover `»` on block 0 -> RevertToRight + `fc-gutter-hover-hint`.
    hover_sel(vcx, "fc-gutter-revert-0");
    app.read_with(vcx, |a, _| {
        let h = a.hovered_gutter_block.as_ref().expect("fc revert hover");
        assert_eq!(h.prefix, "fc");
        assert_eq!(h.block_id, 0);
        assert_eq!(h.action, GutterHoverActionKind::RevertToRight);
    });
    assert!(vcx.debug_bounds("fc-gutter-hover-hint").is_some());

    // Hover `×` on pure-addition block 1 -> DiscardAddedRight + `fc-gutter-hover-hint`.
    hover_sel(vcx, "fc-gutter-revert-1");
    app.read_with(vcx, |a, _| {
        let h = a.hovered_gutter_block.as_ref().expect("fc discard hover");
        assert_eq!(h.prefix, "fc");
        assert_eq!(h.block_id, 1);
        assert_eq!(h.action, GutterHoverActionKind::DiscardAddedRight);
    });

    // 3. Single-click directly on the Right-pane code cell next to Change #1 -> immediately enters live editable mode!
    let gutter0 = vcx
        .debug_bounds("fc-gutter-stage-0")
        .expect("fc-gutter-stage-0 bounds");
    let right_click_pos = gpui_kit::point(
        gutter0.origin.x + gutter0.size.width + gpui_kit::px(60.0),
        gutter0.center().y,
    );
    vcx.simulate_mouse_move(right_click_pos, None, Default::default());
    vcx.simulate_click(right_click_pos, Default::default());
    draw(vcx);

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
        assert!(
            a.code_editor_input
                .read(cx)
                .value()
                .contains("let v12 = 1200;")
        );
    });

    // Edit text directly in the right pane and save via `SaveActiveEditor` (Ctrl+S)!
    let edited = "fn replaced_from_compare() {\n    let ok = true;\n}\n";
    app.update_in(vcx, |a, w, cx| {
        a.code_editor_input
            .update(cx, |s, cx| s.set_value(edited, w, cx));
    });
    draw(vcx);
    vcx.dispatch_action(pathfinder_app::actions::SaveActiveEditor);
    draw(vcx);
    assert_eq!(
        fs::read_to_string(repo.root().join("src/edit_me.rs")).unwrap(),
        edited
    );

    // 4. Stage file so it becomes purely staged (`IndexVsHead`), re-open File Compare,
    // click Right pane to edit Index directly and save back to Git Index!
    repo.stage_files(&["src/edit_me.rs".into()]).unwrap();
    app.update(vcx, |a, cx| {
        a.close_special_view(cx);
        a.refresh_active_repo_with_recount(false, cx);
    });
    draw(vcx);
    app.update(vcx, |a, cx| {
        a.open_file_compare(Some("src/edit_me.rs".into()), cx);
    });
    draw(vcx);
    draw(vcx);
    let badge = vcx
        .debug_bounds("fc-editable-badge")
        .expect("staged File Compare must also allow editing Right (Index) pane");
    vcx.simulate_mouse_move(badge.center(), None, Default::default());
    vcx.simulate_click(badge.center(), Default::default());
    draw(vcx);
    let idx_edited = "fn staged_index_edit() {}\n";
    app.update_in(vcx, |a, w, cx| {
        a.code_editor_input
            .update(cx, |s, cx| s.set_value(idx_edited, w, cx));
        a.save_file_compare_right(cx);
    });
    draw(vcx);
    let (_, idx_content, _) = repo.read_index_editor_contents("src/edit_me.rs").unwrap();
    assert_eq!(idx_content.as_deref(), Some(idx_edited));
}
