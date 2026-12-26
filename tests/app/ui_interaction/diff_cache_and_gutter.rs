use super::common::*;
use crate::foundation::{DiffViewMode, Perspective};
use crate::git::CommitOptions;
use crate::ui::views::diff_gutter::DIFF_GUTTER_WIDTH;
use gpui_kit::{Modifiers, TestAppContext};
use std::fs;

#[gpui_kit::test]
fn test_diff_prefetch_serves_neighbors_instantly_from_ram_cache(cx: &mut TestAppContext) {
    let names: Vec<String> = (0..15).map(|i| format!("src/mod_{i:02}.rs")).collect();
    let refs: Vec<&str> = names.iter().map(String::as_str).collect();
    let (repo_dir, _repo) = create_repo_with_files(&refs);
    let (_cfg, app, mut vcx) = init_app(cx, Some(repo_dir.path().to_path_buf()));

    click_selector(&mut vcx, "file-row-0", Modifiers::default());
    vcx.run_until_parked();
    draw(&mut vcx);
    app.read_with(&vcx, |a, _| {
        let tab = a.active_tab().unwrap();
        assert!(
            tab.diff_cache.working_tree_len() >= 6,
            "expected active file + 5 neighbors cached, got {}",
            tab.diff_cache.working_tree_len()
        );
    });

    app.update(&mut vcx, |a, cx| {
        a.select_file("src/mod_01.rs".to_string(), false, cx);
    });
    app.read_with(&vcx, |a, _| {
        let tab = a.active_tab().unwrap();
        assert!(!tab.diff_loading, "prefetched working-tree neighbor must load synchronously without spinner");
        assert_eq!(tab.current_diffs.first().map(crate::git::FileDiff::display_path), Some("src/mod_01.rs"));
    });
    vcx.run_until_parked();

    app.update(&mut vcx, |a, cx| {
        a.select_file("src/mod_07.rs".to_string(), false, cx);
    });
    vcx.run_until_parked();
    app.read_with(&vcx, |a, _| {
        let tab = a.active_tab().unwrap();
        assert!(
            tab.diff_cache.working_tree_len() >= 11,
            "expected +/-5 neighbors around row 7 cached, got {}",
            tab.diff_cache.working_tree_len()
        );
    });

    for target in ["src/mod_02.rs", "src/mod_06.rs", "src/mod_08.rs", "src/mod_12.rs"] {
        app.update(&mut vcx, |a, cx| {
            a.select_file(target.to_string(), false, cx);
        });
        app.read_with(&vcx, |a, _| {
            let tab = a.active_tab().unwrap();
            assert!(!tab.diff_loading, "neighbor {target} must be served synchronously from RAM cache");
            assert_eq!(tab.current_diffs.first().map(crate::git::FileDiff::display_path), Some(target));
        });
    }

    app.update(&mut vcx, |a, cx| {
        a.set_perspective(Perspective::LogGraph, cx);
    });
    vcx.run_until_parked();
    draw(&mut vcx);
    click_selector(&mut vcx, "lg-row-1", Modifiers::default());
    vcx.run_until_parked();
    draw(&mut vcx);
    app.read_with(&vcx, |a, _| {
        let tab = a.active_tab().unwrap();
        assert!(
            tab.diff_cache.commit_len() >= 6,
            "expected commit file 0 + 5 neighbors cached, got {}",
            tab.diff_cache.commit_len()
        );
    });

    app.update(&mut vcx, |a, cx| {
        a.select_commit_file_async(1, cx);
    });
    app.read_with(&vcx, |a, _| {
        let tab = a.active_tab().unwrap();
        assert!(!tab.commit_diff_loading, "prefetched commit neighbor must load synchronously without spinner");
        assert_eq!(
            tab.selected_commit_diffs.first().map(crate::git::FileDiff::display_path),
            Some("src/mod_01.rs")
        );
    });
}

#[gpui_kit::test]
fn test_smartgit_split_gutter_lanes_never_overlap_across_adjacent_blocks(cx: &mut TestAppContext) {
    let (repo_dir, repo) = create_repo_with_files(&["src/window.rs"]);
    let base = [
        "fn persist() {",
        "    let a = 1;",
        "    let b = 2;",
        "    let value = json!({\"revision\":1,\"maximized\":true,\"fullScreen\":false,\"bounds\":{\"x\":10,\"y\":20,\"width\":800,\"height\":600}});",
        "    let _ = save(&value);",
        "    let tail1 = 1;",
        "    let tail2 = 2;",
        "    let tail3 = 3;",
        "    let del_a = 10;",
        "    let del_b = 20;",
        "    let del_c = 30;",
        "    let end1 = 1;",
        "    let end2 = 2;",
        "}",
    ]
    .join("\n")
        + "\n";
    fs::write(repo.root().join("src/window.rs"), &base).unwrap();
    repo.stage_files(&["src/window.rs".into()]).unwrap();
    repo.commit(&CommitOptions { message: "seed window".into(), ..Default::default() }).unwrap();

    let updated = [
        "fn persist() {",
        "    let a = 1;",
        "    let b = 2;",
        "    let round = |p: Pixels| f32::from(p).round() as i32;",
        "    let value = json!({",
        "        \"revision\": 1,",
        "        \"maximized\": true,",
        "        \"fullScreen\": false,",
        "        \"bounds\": {",
        "            \"x\": 10,",
        "            \"y\": 20,",
        "        }",
        "    });",
        "    let _ = save(&value);",
        "    let tail1 = 1;",
        "    let tail2 = 2;",
        "    let tail3 = 3;",
        "    let end1 = 1;",
        "    let end2 = 2;",
        "}",
    ]
    .join("\n")
        + "\n";
    fs::write(repo.root().join("src/window.rs"), &updated).unwrap();

    let (_cfg, app, mut vcx) = init_app(cx, Some(repo_dir.path().to_path_buf()));
    app.update(&mut vcx, |a, cx| {
        a.settings.diff_mode = DiffViewMode::Split;
        a.settings.diff_word_wrap = true;
        a.select_file("src/window.rs".into(), false, cx);
    });
    vcx.run_until_parked();
    draw(&mut vcx);

    let gutter = bounds_of(&mut vcx, "ch-gutter-col-0");
    assert!((f32::from(gutter.size.width) - DIFF_GUTTER_WIDTH).abs() <= 1.0);

    let mod_rev = bounds_of(&mut vcx, "ch-gutter-revert-0");
    let mod_stg = bounds_of(&mut vcx, "ch-gutter-stage-0");
    let add_disc = bounds_of(&mut vcx, "ch-gutter-revert-1");
    let add_stg = bounds_of(&mut vcx, "ch-gutter-stage-1");
    let del_rev = bounds_of(&mut vcx, "ch-gutter-revert-2");
    let del_stg = bounds_of(&mut vcx, "ch-gutter-stage-2");

    assert!(mod_rev.right() < gutter.center().x);
    assert!(mod_stg.left() > gutter.center().x);
    assert!(add_disc.left() > gutter.center().x);
    assert!(add_disc.right() <= add_stg.left() + gpui_kit::px(0.5));
    assert!(
        f32::from(add_disc.top()) >= f32::from(mod_stg.bottom()) - 0.5,
        "PureAddition lane ({add_disc:?}) must sit cleanly below Modified lane ({mod_stg:?})"
    );
    assert!(f32::from(add_disc.size.height) >= 80.0);

    assert!(del_rev.right() < gutter.center().x);
    assert!(del_stg.right() < gutter.center().x);
    assert!(del_rev.right() <= del_stg.left() + gpui_kit::px(0.5));
    assert!(f32::from(del_rev.size.height) >= 40.0);

    click_selector(&mut vcx, "ch-gutter-stage-2", Modifiers::default());
    app.read_with(&vcx, |a, _| {
        assert!(a.active_tab().unwrap().status.staged_count() >= 1);
    });
}

#[gpui_kit::test]
fn test_smartgit_hidden_gap_single_line_split_and_temporary_expand(cx: &mut TestAppContext) {
    let (repo_dir, repo) = create_repo_with_files(&["src/gaps.rs", "src/other.rs"]);
    let base: String = (1..=35).map(|i| format!("let line_{i:02} = {i};\n")).collect();
    fs::write(repo.root().join("src/gaps.rs"), &base).unwrap();
    repo.stage_files(&["src/gaps.rs".into()]).unwrap();
    repo.commit(&CommitOptions { message: "seed gaps".into(), ..Default::default() }).unwrap();

    let updated: String = (1..=35)
        .map(|i| match i {
            3 => "let line_03 = 300;\n".to_string(),
            14 => "let line_14 = 1400;\n".to_string(),
            _ => format!("let line_{i:02} = {i};\n"),
        })
        .collect();
    fs::write(repo.root().join("src/gaps.rs"), &updated).unwrap();
    fs::write(repo.root().join("src/other.rs"), "modified other\n").unwrap();

    let (_cfg, app, mut vcx) = init_app(cx, Some(repo_dir.path().to_path_buf()));
    app.update(&mut vcx, |a, cx| {
        a.settings.diff_mode = DiffViewMode::Split;
        a.settings.diff_compact = true;
        a.select_file("src/gaps.rs".into(), false, cx);
    });
    vcx.run_until_parked();
    draw(&mut vcx);

    assert!(vcx.debug_bounds("ch-gap-row-0").is_none(), "no top bar when line 1 is already visible");
    let gap_row = bounds_of(&mut vcx, "ch-gap-row-1");
    let gap_left = bounds_of(&mut vcx, "ch-gap-left-1");
    let gap_center = bounds_of(&mut vcx, "ch-gap-center-1");
    let gap_right = bounds_of(&mut vcx, "ch-gap-right-1");
    assert!(
        f32::from(gap_row.size.height) <= crate::state::DIFF_LINE_HEIGHT + 0.5,
        "hidden gap bar must be single-line height, got {:?}",
        gap_row.size.height
    );
    assert!(
        (f32::from(gap_center.size.width) - DIFF_GUTTER_WIDTH).abs() <= 1.0,
        "center gutter gap divider must match DIFF_GUTTER_WIDTH"
    );
    assert!(gap_left.right() <= gap_center.left() + gpui_kit::px(0.5));
    assert!(gap_right.left() >= gap_center.right() - gpui_kit::px(0.5));
    assert!(vcx.debug_bounds("ch-gap-row-2").is_some(), "trailing hidden lines bar must render at bottom");

    click_selector(&mut vcx, "ch-gap-show-1", Modifiers::default());
    app.read_with(&vcx, |a, _| {
        assert!(a.settings.diff_compact, "expanding one gap must not flip global diff_compact");
        let fd = a.active_tab().unwrap().current_diffs.first().unwrap();
        assert_eq!(fd.hunks.len(), 1, "only middle gap should merge into 1 hunk");
        assert!(fd.hidden_lines_after_last_hunk() > 0, "trailing gap must stay hidden");
        assert!(fd.hunks[0].lines.iter().any(|l| l.content == "let line_08 = 8;"));
    });
    assert!(vcx.debug_bounds("ch-gap-row-2").is_none());
    assert!(vcx.debug_bounds("ch-gap-row-1").is_some(), "trailing gap now sits at index 1 and stays hidden");

    app.update(&mut vcx, |a, cx| {
        a.select_file("src/other.rs".into(), false, cx);
    });
    vcx.run_until_parked();
    app.update(&mut vcx, |a, cx| {
        a.select_file("src/gaps.rs".into(), false, cx);
    });
    draw(&mut vcx);
    app.read_with(&vcx, |a, _| {
        let tab = a.active_tab().unwrap();
        assert!(!tab.diff_loading, "re-selecting cached file must serve compact diff immediately");
        let fd = tab.current_diffs.first().unwrap();
        assert_eq!(fd.hunks.len(), 2, "re-selecting file must restore collapsed hidden gap");
        assert_eq!(fd.hidden_lines_before_hunk(1), 4);
    });
    assert!(vcx.debug_bounds("ch-gap-row-1").is_some());
    assert!(vcx.debug_bounds("ch-gap-row-2").is_some());
}
