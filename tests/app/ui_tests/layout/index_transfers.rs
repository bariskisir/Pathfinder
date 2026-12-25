use super::*;

#[gpui_kit::test]
fn test_3pane_index_editor_per_hunk_transfer_and_navigation(cx: &mut TestAppContext) {
    let (repo_dir, repo) = create_temp_git_repo();
    let head_lines: Vec<String> = (1..=20).map(|i| format!("let line_{i} = {i};")).collect();
    let mut index_lines = head_lines.clone();
    index_lines[1] = "let line_2 = 200;".into();
    let mut wt_lines = index_lines.clone();
    wt_lines[17] = "let line_18 = 1800;".into();

    let rel = "src/hunks.rs";
    std::fs::write(repo.root().join(rel), head_lines.join("\n") + "\n").unwrap();
    Command::new("git").args(["add", rel]).current_dir(repo.root()).output().unwrap();
    Command::new("git").args(["commit", "-m", "add hunks file"]).current_dir(repo.root()).output().unwrap();

    std::fs::write(repo.root().join(rel), index_lines.join("\n") + "\n").unwrap();
    Command::new("git").args(["add", rel]).current_dir(repo.root()).output().unwrap();
    std::fs::write(repo.root().join(rel), wt_lines.join("\n") + "\n").unwrap();

    let (app_entity, vcx, _settings_dir) = init_test_app(cx, &repo_dir);
    app_entity.update_in(vcx, |a, w, cx| {
        a.select_file(rel.into(), false, cx);
        a.open_index_editor(w, cx);
    });
    vcx.run_until_parked();
    vcx.update(|w, cx| w.draw(cx).clear(cx));

    for sel in [
        "index-editor-view",
        "ie-save",
        "ie-prev-change",
        "ie-next-change",
        "ie-take-left",
        "ie-take-right",
        "ie-copy-head-to-index",
        "ie-clear-index",
        "ie-copy-wt-to-index",
        "ie-index-editor",
        "index-editor-overview-ruler",
        "ie-status-bar",
    ] {
        assert!(vcx.debug_bounds(sel).is_some(), "missing `{sel}`");
    }

    click_sel(vcx, "ie-take-left");
    app_entity.read_with(vcx, |app, cx| {
        let val = app.code_editor_input.read(cx).value().to_string();
        assert!(val.contains("let line_2 = 2;"), "HEAD line 2 should be restored");
        assert!(val.contains("let line_18 = 18;"), "line 18 must stay unchanged on partial take-left: {val}");
    });

    click_sel(vcx, "ie-next-change");
    click_sel(vcx, "ie-take-right");
    app_entity.read_with(vcx, |app, cx| {
        let val = app.code_editor_input.read(cx).value().to_string();
        assert!(val.contains("let line_2 = 2;"));
        assert!(val.contains("let line_18 = 1800;"), "WT line 18 should be applied into Index: {val}");
    });
}

#[gpui_kit::test]
fn test_split_diff_gutter_buttons_align_to_respective_ribbon_side(cx: &mut TestAppContext) {
    let (repo_dir, repo) = create_temp_git_repo();
    let base_lines: Vec<String> = (1..=30).map(|i| format!("let v{i} = {i};")).collect();
    let rel = "src/aligned.rs";
    fs::write(repo.root().join(rel), base_lines.join("\n") + "\n").unwrap();
    repo.stage_files(&[rel.into()]).unwrap();
    repo.commit(&CommitOptions { message: "add aligned.rs".into(), ..Default::default() }).unwrap();

    let mut staged_lines = base_lines;
    staged_lines[1] = "let v2 = 222;".into();
    staged_lines.insert(15, "let added_only = 777;".into());
    fs::write(repo.root().join(rel), staged_lines.join("\n") + "\n").unwrap();
    repo.stage_files(&[rel.into()]).unwrap();

    let settings_dir = TempDir::new().unwrap();
    let settings_path = settings_dir.path().join("preferences.json");
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::actions::bind_shortcuts(cx);
    });
    let (app, vcx) = cx.add_window_view(|window, cx| {
        let mut settings = AppSettings::default();
        settings.updates.auto_check_on_startup = false;
        settings.diff_mode = DiffViewMode::Split;
        PathFinderApp::new(settings, settings_path, Some(repo_dir.path().to_path_buf()), window, cx)
    });
    vcx.run_until_parked();
    app.update(vcx, |a, cx| {
        a.select_file(rel.into(), false, cx);
        a.set_diff_scope(DiffScope::IndexVsHead, cx);
    });
    vcx.run_until_parked();
    vcx.update(|w, cx| w.draw(cx).clear(cx));

    let g0 = vcx.debug_bounds("ch-gutter-col-0").expect("ch-gutter-col-0");
    let g1 = vcx.debug_bounds("ch-gutter-col-1").expect("ch-gutter-col-1");
    let mod_btn = vcx.debug_bounds("ch-gutter-unstage-0").expect("ch-gutter-unstage-0");
    let add_btn = vcx.debug_bounds("ch-gutter-unstage-1").expect("ch-gutter-unstage-1");

    assert!(
        mod_btn.center().x < g0.center().x,
        "Modified `»` unstage button must hug left half of gutter ({} < {})",
        f32::from(mod_btn.center().x),
        f32::from(g0.center().x)
    );
    assert!(
        add_btn.center().x > g1.center().x,
        "PureAddition `×` unstage button must hug right half of gutter ({} > {})",
        f32::from(add_btn.center().x),
        f32::from(g1.center().x)
    );
    let mod_cell = vcx.debug_bounds("ch-left-cell-0-1").expect("ch-left-cell-0-1");
    assert!(
        (f32::from(mod_btn.center().y) - f32::from(mod_cell.center().y)).abs() <= 2.0,
        "Modified `»` unstage button center y ({}) must align with its line ({})",
        f32::from(mod_btn.center().y),
        f32::from(mod_cell.center().y)
    );
}

#[gpui_kit::test]
fn test_3pane_index_editor_ignores_crlf_vs_lf_line_ending_noise(cx: &mut TestAppContext) {
    use crate::ui::views::index_editor::IeChangeKind;

    let (repo_dir, repo) = create_temp_git_repo();
    let head_lines: Vec<String> = (1..=90).map(|i| format!("let v{i} = {i};")).collect();
    let rel = "src/crlf_test.rs";
    fs::write(repo.root().join(rel), head_lines.join("\n") + "\n").unwrap();
    Command::new("git").args(["add", rel]).current_dir(repo.root()).output().unwrap();
    Command::new("git").args(["commit", "-m", "base lf file"]).current_dir(repo.root()).output().unwrap();

    let mut index_lines = head_lines;
    index_lines[71] = "let v72 = 7200;".into();
    index_lines[80] = "let v81 = 8100;".into();
    let lf_text = index_lines.join("\n") + "\n";
    let crlf_text = index_lines.join("\r\n") + "\r\n";

    fs::write(repo.root().join(rel), &lf_text).unwrap();
    Command::new("git").args(["add", rel]).current_dir(repo.root()).output().unwrap();
    fs::write(repo.root().join(rel), &crlf_text).unwrap();

    let (app_entity, vcx, _settings_dir) = init_test_app(cx, &repo_dir);
    app_entity.update_in(vcx, |a, w, cx| {
        a.select_file(rel.into(), false, cx);
        a.open_index_editor(w, cx);
    });
    vcx.run_until_parked();
    vcx.update(|w, cx| w.draw(cx).clear(cx));
    vcx.update(|w, cx| w.draw(cx).clear(cx));

    app_entity.read_with(vcx, |app, _| {
        let ActiveSpecialView::IndexEditor { doc, current_change_idx, .. } =
            &app.active_tab().unwrap().special_view
        else {
            panic!("expected IndexEditor view");
        };
        assert_eq!(doc.changes.len(), 2, "expected exactly 2 localized changes, got {:?}", doc.changes);
        assert!(
            doc.right_blocks.is_empty(),
            "CRLF vs LF difference alone must NOT highlight Working Tree pane as modified"
        );
        assert_eq!(
            doc.rows[0].index.as_ref().unwrap().kind,
            IeChangeKind::Context,
            "unchanged leading lines must remain Context, not Modified"
        );
        assert_eq!(doc.changes[0].index_line_1based, 72);
        assert!(doc.changes[0].left_block.is_some());
        assert!(doc.changes[0].right_block.is_none());
        assert_eq!(*current_change_idx, 0);
    });

    click_sel(vcx, "ie-next-change");
    app_entity.read_with(vcx, |app, _| {
        let ActiveSpecialView::IndexEditor { doc, current_change_idx, .. } =
            &app.active_tab().unwrap().special_view
        else {
            panic!("expected IndexEditor view");
        };
        assert_eq!(*current_change_idx, 1);
        assert_eq!(doc.changes[1].index_line_1based, 81);
    });

    click_sel(vcx, "ie-prev-change");
    app_entity.read_with(vcx, |app, _| {
        let ActiveSpecialView::IndexEditor { current_change_idx, .. } = &app.active_tab().unwrap().special_view
        else {
            panic!("expected IndexEditor view");
        };
        assert_eq!(*current_change_idx, 0);
    });
}
