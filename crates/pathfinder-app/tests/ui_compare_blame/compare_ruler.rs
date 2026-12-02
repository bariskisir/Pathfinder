use crate::common::{click_selector, create_temp_git_repo, draw_frame, launch_app};
use gpui_kit::TestAppContext;
use pathfinder_app::state::ActiveSpecialView;
use pathfinder_app::ui::views::overview_ruler::OverviewMarkerKind;
use pathfinder_git::CommitOptions;
use std::fs;

#[gpui_kit::test]
fn test_file_compare_full_file_default_and_overview_ruler(cx: &mut TestAppContext) {
    let (repo_dir, repo) = create_temp_git_repo();
    let base: Vec<String> = (1..=90).map(|i| format!("let line_{i} = {i};")).collect();
    fs::write(
        repo.root().join("src/long.rs"),
        format!("{}\n", base.join("\n")),
    )
    .unwrap();
    repo.stage_files(&["src/long.rs".to_string()]).unwrap();
    repo.commit(&CommitOptions {
        message: "add long file".into(),
        ..Default::default()
    })
    .unwrap();

    // Create 3 distinct changes: modified (~line 10), added (~line 45), removed (~line 80).
    let mut edited = base.clone();
    edited[9] = "let line_10 = 999; // modified".into();
    edited.insert(45, "let inserted_mid = 450;".into());
    edited.remove(80);
    fs::write(
        repo.root().join("src/long.rs"),
        format!("{}\n", edited.join("\n")),
    )
    .unwrap();

    let (_sdir, app_entity, vcx) = launch_app(cx, repo_dir.path().to_path_buf());

    // Changes pane stays Compact by default.
    app_entity.read_with(vcx, |app, _| {
        assert!(
            app.settings.diff_compact,
            "Changes pane must remain Compact"
        );
    });

    // Open File Compare -> MUST default to Full File (compact == false) with precomputed ruler.
    app_entity.update(vcx, |app, cx| {
        app.open_file_compare(Some("src/long.rs".into()), cx);
    });
    draw_frame(vcx);

    app_entity.read_with(vcx, |app, _| {
        match &app.active_tab().unwrap().special_view {
            ActiveSpecialView::FileCompare {
                compact,
                diffs,
                overview_ruler,
                current_change_idx,
                ..
            } => {
                assert!(!*compact, "File Compare must default to Full File mode");
                assert_eq!(*current_change_idx, 0);
                let shown: usize = diffs[0].hunks.iter().map(|h| h.lines.len()).sum();
                assert!(
                    shown >= 90,
                    "Full file mode must include all lines, got {shown}"
                );
                assert_eq!(overview_ruler.markers.len(), 3);
                assert_eq!(overview_ruler.markers[0].kind, OverviewMarkerKind::Modified);
                assert_eq!(overview_ruler.markers[1].kind, OverviewMarkerKind::Added);
                assert_eq!(overview_ruler.markers[2].kind, OverviewMarkerKind::Removed);
                assert!(
                    overview_ruler.markers[0].start_frac < overview_ruler.markers[1].start_frac
                );
                assert!(
                    overview_ruler.markers[1].start_frac < overview_ruler.markers[2].start_frac
                );
            }
            other => panic!("expected FileCompare, got {other:?}"),
        }
        assert!(
            app.settings.diff_compact,
            "Opening File Compare must not alter Changes compact"
        );
    });

    let ruler_bounds = vcx
        .debug_bounds("file-compare-overview-ruler")
        .expect("overview ruler must be rendered");
    let m0 = vcx.debug_bounds("fc-ruler-marker-0").expect("marker 0");
    let m2 = vcx.debug_bounds("fc-ruler-marker-2").expect("marker 2");
    assert!(
        m0.origin.y < m2.origin.y,
        "markers must be ordered proportionally"
    );
    assert!(m2.origin.x >= ruler_bounds.origin.x);

    // Clicking marker 2 jumps to change index 2.
    click_selector(vcx, "fc-ruler-marker-2");
    app_entity.read_with(vcx, |app, _| {
        if let ActiveSpecialView::FileCompare {
            current_change_idx, ..
        } = &app.active_tab().unwrap().special_view
        {
            assert_eq!(*current_change_idx, 2);
        } else {
            panic!("expected FileCompare");
        }
    });

    // Compact toggle still works in File Compare independently of Changes pane setting.
    click_selector(vcx, "fc-compact");
    app_entity.read_with(vcx, |app, _| {
        if let ActiveSpecialView::FileCompare { compact, diffs, .. } =
            &app.active_tab().unwrap().special_view
        {
            assert!(*compact, "fc-compact toggle must switch to Compact");
            let shown: usize = diffs[0].hunks.iter().map(|h| h.lines.len()).sum();
            assert!(
                shown < 60,
                "Compact mode must collapse unchanged lines, got {shown}"
            );
        }
        assert!(app.settings.diff_compact);
    });
}
