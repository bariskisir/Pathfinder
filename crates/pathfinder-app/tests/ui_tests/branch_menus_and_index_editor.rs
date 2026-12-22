use super::common::prelude::*;
use pathfinder_app::state::BranchSectionKind;
use pathfinder_core::DiffViewMode;
use pathfinder_git::DiffScope;
use std::process::Command;

fn init_test_app<'a>(
    cx: &'a mut TestAppContext,
    repo_dir: &TempDir,
) -> (
    gpui_kit::Entity<PathFinderApp>,
    &'a mut gpui_kit::VisualTestContext,
    TempDir,
) {
    let settings_dir = TempDir::new().unwrap();
    let settings_path = settings_dir.path().join("settings.json");

    cx.update(|cx| {
        gpui_kit::init(cx);
        pathfinder_app::actions::bind_shortcuts(cx);
    });

    let (app_entity, vcx) = cx.add_window_view(|window, cx| {
        let mut settings = AppSettings::default();
        settings.updates.auto_check_on_startup = false;
        PathFinderApp::new(
            settings,
            settings_path.clone(),
            Some(repo_dir.path().to_path_buf()),
            window,
            cx,
        )
    });
    vcx.run_until_parked();
    (app_entity, vcx, settings_dir)
}

fn assert_vertical_order(vcx: &mut VisualTestContext, ids: &[&'static str], label: &str) {
    let mut prev_y = -1.0_f32;
    for &sel in ids {
        let bounds = vcx
            .debug_bounds(sel)
            .unwrap_or_else(|| panic!("expected `{sel}` in {label}"));
        let y = f32::from(bounds.origin.y);
        assert!(
            y > prev_y,
            "expected `{sel}` (y={y}) below previous item (y={prev_y}) in {label}"
        );
        prev_y = y;
    }
}

fn click_sel(vcx: &mut VisualTestContext, sel: &'static str) {
    vcx.run_until_parked();
    vcx.update(|w, cx| w.draw(cx).clear(cx));
    let pos = vcx
        .debug_bounds(sel)
        .unwrap_or_else(|| panic!("missing `{sel}`"))
        .center();
    vcx.simulate_mouse_move(pos, None, Default::default());
    vcx.simulate_click(pos, Default::default());
    vcx.run_until_parked();
    vcx.update(|w, cx| w.draw(cx).clear(cx));
}

#[gpui_kit::test]
fn test_branch_and_remote_context_menu_layouts(cx: &mut TestAppContext) {
    let (repo_dir, repo) = create_temp_git_repo();
    Command::new("git")
        .args([
            "remote",
            "add",
            "origin",
            "https://github.com/octo/repo.git",
        ])
        .current_dir(repo.root())
        .output()
        .unwrap();
    let (app_entity, vcx, _settings_dir) = init_test_app(cx, &repo_dir);

    // 1. Local Branch (current)
    vcx.update(|_w, cx| {
        app_entity.update(cx, |app, cx| {
            app.open_context_menu(
                ContextMenuTarget::LocalBranch {
                    name: "master".into(),
                    is_current: true,
                },
                point(px(24.0), px(12.0)),
                cx,
            );
        });
    });
    vcx.update(|w, cx| w.draw(cx).clear(cx));

    assert_vertical_order(
        vcx,
        &[
            "ctx-br-co",
            "ctx-br-mg",
            "ctx-br-rb",
            "ctx-br-ff",
            "ctx-br-push",
            "ctx-br-push-to",
            "ctx-br-filter-log",
            "ctx-br-rst",
            "ctx-br-rst-adv",
            "ctx-br-ren",
            "ctx-br-del",
            "ctx-br-up",
            "ctx-br-unset-up",
            "ctx-br-copy-link",
            "ctx-br-copy-name",
            "ctx-br-tag-details",
        ],
        "LocalBranch context menu",
    );

    // Click Copy Branch Link -> writes GitHub URL to clipboard and does NOT use any third-party brand
    click_sel(vcx, "ctx-br-copy-link");
    app_entity.read_with(vcx, |app, _| {
        let txt = app
            .toast
            .as_ref()
            .map(|t| t.text.as_str())
            .unwrap_or_default();
        assert!(txt.contains("https://github.com/octo/repo/tree/"), "{txt}");
    });

    // 2. Remote Branch
    vcx.update(|_w, cx| {
        app_entity.update(cx, |app, cx| {
            app.open_context_menu(
                ContextMenuTarget::RemoteBranch {
                    name: "origin/main".into(),
                },
                point(px(24.0), px(12.0)),
                cx,
            );
        });
    });
    vcx.update(|w, cx| w.draw(cx).clear(cx));
    assert_vertical_order(
        vcx,
        &[
            "ctx-rbr-co",
            "ctx-rbr-mg",
            "ctx-rbr-rb",
            "ctx-rbr-push",
            "ctx-rbr-push-to",
            "ctx-rbr-filter-log",
            "ctx-rbr-rst",
            "ctx-rbr-rst-adv",
            "ctx-rbr-del",
            "ctx-rbr-copy-link",
            "ctx-rbr-copy-name",
            "ctx-rbr-tag-details",
        ],
        "RemoteBranch context menu",
    );

    // 3. Remote Group (`origin`) + Providers submenu + Rename modal
    vcx.update(|_w, cx| {
        app_entity.update(cx, |app, cx| {
            app.open_context_menu(
                ContextMenuTarget::BranchSection {
                    kind: BranchSectionKind::Remote("origin".into()),
                    url: Some("https://github.com/octo/repo.git".into()),
                },
                point(px(24.0), px(12.0)),
                cx,
            );
        });
    });
    vcx.update(|w, cx| w.draw(cx).clear(cx));
    assert_vertical_order(
        vcx,
        &[
            "ctx-rem-push-to",
            "ctx-rem-pull",
            "ctx-rem-fetch",
            "ctx-rem-fetch-more",
            "ctx-rem-rename",
            "ctx-rem-remove",
            "ctx-rem-copy-url",
            "ctx-rem-set-depth",
            "ctx-rem-providers",
            "ctx-rem-props",
            "ctx-rem-tag-details",
        ],
        "Remote group context menu",
    );

    let prov_bounds = vcx.debug_bounds("ctx-rem-providers").unwrap();
    vcx.simulate_mouse_move(prov_bounds.center(), None, Default::default());
    vcx.simulate_click(prov_bounds.center(), Default::default());
    vcx.update(|w, cx| w.draw(cx).clear(cx));
    assert!(vcx.debug_bounds("ctx-sub-rem-providers").is_some());
    assert!(vcx.debug_bounds("ctx-rem-prov-open").is_some());
    assert!(vcx.debug_bounds("ctx-rem-prov-prs").is_some());

    click_sel(vcx, "ctx-rem-rename");
    app_entity.read_with(vcx, |app, _| {
        assert!(matches!(
            &app.modal,
            ActiveModal::RenameRemote { old_name } if old_name == "origin"
        ));
    });
    click_sel(vcx, "m-cancel");

    // 4. Local Branches Group header
    vcx.update(|_w, cx| {
        app_entity.update(cx, |app, cx| {
            app.open_context_menu(
                ContextMenuTarget::BranchSection {
                    kind: BranchSectionKind::Local,
                    url: None,
                },
                point(px(24.0), px(12.0)),
                cx,
            );
        });
    });
    vcx.update(|w, cx| w.draw(cx).clear(cx));
    assert_vertical_order(
        vcx,
        &["ctx-sec-add-branch", "ctx-sec-tag-details"],
        "Local group",
    );
}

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
    Command::new("git")
        .args(["add", rel])
        .current_dir(repo.root())
        .output()
        .unwrap();
    Command::new("git")
        .args(["commit", "-m", "add hunks file"])
        .current_dir(repo.root())
        .output()
        .unwrap();

    std::fs::write(repo.root().join(rel), index_lines.join("\n") + "\n").unwrap();
    Command::new("git")
        .args(["add", rel])
        .current_dir(repo.root())
        .output()
        .unwrap();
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

    // Hunk 0 (line 2: HEAD -> Index). Applying `ie-take-left` restores line 2 while keeping line 18 untouched.
    click_sel(vcx, "ie-take-left");
    app_entity.read_with(vcx, |app, cx| {
        let val = app.code_editor_input.read(cx).value().to_string();
        assert!(
            val.contains("let line_2 = 2;"),
            "HEAD line 2 should be restored"
        );
        assert!(
            val.contains("let line_18 = 18;"),
            "line 18 must stay unchanged on partial take-left: {val}"
        );
    });

    // Step to Change #2 (line 18: Working Tree diff `right_block`); `ie-take-right` pulls ONLY line 18 from WT!
    click_sel(vcx, "ie-next-change");
    click_sel(vcx, "ie-take-right");
    app_entity.read_with(vcx, |app, cx| {
        let val = app.code_editor_input.read(cx).value().to_string();
        assert!(val.contains("let line_2 = 2;"));
        assert!(
            val.contains("let line_18 = 1800;"),
            "WT line 18 should be applied into Index: {val}"
        );
    });
}

#[gpui_kit::test]
fn test_split_diff_gutter_buttons_align_to_respective_ribbon_side(cx: &mut TestAppContext) {
    let (repo_dir, repo) = create_temp_git_repo();
    let base_lines: Vec<String> = (1..=30).map(|i| format!("let v{i} = {i};")).collect();
    let rel = "src/aligned.rs";
    fs::write(repo.root().join(rel), base_lines.join("\n") + "\n").unwrap();
    repo.stage_files(&[rel.into()]).unwrap();
    repo.commit(&CommitOptions {
        message: "add aligned.rs".into(),
        ..Default::default()
    })
    .unwrap();

    // Stage hunk 0 = Modified (line 2) and hunk 1 = PureAddition (after line 15).
    let mut staged_lines = base_lines;
    staged_lines[1] = "let v2 = 222;".into();
    staged_lines.insert(15, "let added_only = 777;".into());
    fs::write(repo.root().join(rel), staged_lines.join("\n") + "\n").unwrap();
    repo.stage_files(&[rel.into()]).unwrap();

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
    vcx.run_until_parked();
    app.update(vcx, |a, cx| {
        a.select_file(rel.into(), false, cx);
        a.set_diff_scope(DiffScope::IndexVsHead, cx);
    });
    vcx.run_until_parked();
    vcx.update(|w, cx| w.draw(cx).clear(cx));

    let g0 = vcx
        .debug_bounds("ch-gutter-col-0")
        .expect("ch-gutter-col-0");
    let g1 = vcx
        .debug_bounds("ch-gutter-col-1")
        .expect("ch-gutter-col-1");
    let mod_btn = vcx
        .debug_bounds("ch-gutter-unstage-0")
        .expect("ch-gutter-unstage-0");
    let add_btn = vcx
        .debug_bounds("ch-gutter-unstage-1")
        .expect("ch-gutter-unstage-1");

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
}

#[gpui_kit::test]
fn test_3pane_index_editor_ignores_crlf_vs_lf_line_ending_noise(cx: &mut TestAppContext) {
    use pathfinder_app::ui::views::index_editor::IeChangeKind;

    let (repo_dir, repo) = create_temp_git_repo();
    let head_lines: Vec<String> = (1..=90).map(|i| format!("let v{i} = {i};")).collect();
    let rel = "src/crlf_test.rs";
    fs::write(repo.root().join(rel), head_lines.join("\n") + "\n").unwrap();
    Command::new("git")
        .args(["add", rel])
        .current_dir(repo.root())
        .output()
        .unwrap();
    Command::new("git")
        .args(["commit", "-m", "base lf file"])
        .current_dir(repo.root())
        .output()
        .unwrap();

    // Stage LF edits at lines 72 and 81, while leaving Working Tree with identical text using CRLF (`\r\n`).
    let mut index_lines = head_lines;
    index_lines[71] = "let v72 = 7200;".into();
    index_lines[80] = "let v81 = 8100;".into();
    let lf_text = index_lines.join("\n") + "\n";
    let crlf_text = index_lines.join("\r\n") + "\r\n";

    fs::write(repo.root().join(rel), &lf_text).unwrap();
    Command::new("git")
        .args(["add", rel])
        .current_dir(repo.root())
        .output()
        .unwrap();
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
        let ActiveSpecialView::IndexEditor {
            doc,
            current_change_idx,
            ..
        } = &app.active_tab().unwrap().special_view
        else {
            panic!("expected IndexEditor view");
        };
        assert_eq!(
            doc.changes.len(),
            2,
            "expected exactly 2 localized changes, got {:?}",
            doc.changes
        );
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
        let ActiveSpecialView::IndexEditor {
            doc,
            current_change_idx,
            ..
        } = &app.active_tab().unwrap().special_view
        else {
            panic!("expected IndexEditor view");
        };
        assert_eq!(*current_change_idx, 1);
        assert_eq!(doc.changes[1].index_line_1based, 81);
    });

    click_sel(vcx, "ie-prev-change");
    app_entity.read_with(vcx, |app, _| {
        let ActiveSpecialView::IndexEditor {
            current_change_idx, ..
        } = &app.active_tab().unwrap().special_view
        else {
            panic!("expected IndexEditor view");
        };
        assert_eq!(*current_change_idx, 0);
    });
}

#[gpui_kit::test]
fn test_context_menu_submenu_near_bottom_does_not_shift_parent_menu(cx: &mut TestAppContext) {
    let (repo_dir, repo) = create_temp_git_repo();
    Command::new("git")
        .args([
            "remote",
            "add",
            "origin",
            "https://github.com/octo/repo.git",
        ])
        .current_dir(repo.root())
        .output()
        .unwrap();
    let (app_entity, vcx, _settings_dir) = init_test_app(cx, &repo_dir);

    let vp_h = vcx.update(|w, _| f32::from(w.viewport_size().height));
    vcx.update(|_w, cx| {
        app_entity.update(cx, |app, cx| {
            app.open_context_menu(
                ContextMenuTarget::BranchSection {
                    kind: BranchSectionKind::Remote("origin".into()),
                    url: Some("https://github.com/octo/repo.git".into()),
                },
                point(px(24.0), px(vp_h - 40.0)),
                cx,
            );
        });
    });
    vcx.update(|w, cx| w.draw(cx).clear(cx));

    let prov_bounds_before = vcx
        .debug_bounds("ctx-rem-providers")
        .expect("ctx-rem-providers");
    let y_before = f32::from(prov_bounds_before.origin.y);

    vcx.simulate_mouse_move(prov_bounds_before.center(), None, Default::default());
    vcx.update(|w, cx| w.draw(cx).clear(cx));
    vcx.update(|w, cx| w.draw(cx).clear(cx));

    let sub_bounds = vcx
        .debug_bounds("ctx-sub-rem-providers")
        .expect("hovering `Providers` near bottom edge must open `ctx-sub-rem-providers`");
    assert!(
        f32::from(sub_bounds.bottom()) <= vp_h,
        "submenu must stay inside viewport bottom ({} <= {vp_h})",
        f32::from(sub_bounds.bottom())
    );
    let prov_bounds_after = vcx
        .debug_bounds("ctx-rem-providers")
        .expect("ctx-rem-providers after hover");
    let y_after = f32::from(prov_bounds_after.origin.y);
    assert!(
        (y_after - y_before).abs() < 0.5,
        "opening submenu must never shift parent context menu vertically (before={y_before}, after={y_after})"
    );
}
