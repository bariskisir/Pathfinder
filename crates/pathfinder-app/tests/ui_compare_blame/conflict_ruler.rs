use super::common::{click_selector, create_temp_git_repo, draw_frame, launch_app};
use gpui_kit::TestAppContext;
use pathfinder_app::ui::views::overview_ruler::{OverviewMarkerKind, compute_diff_overview_ruler};
use pathfinder_git::{ConflictResolution, DiffHunk, DiffLine, DiffLineKind, FileDiff};
use std::fs;

#[gpui_kit::test]
fn test_conflict_solver_overview_ruler_and_resolution_updates(cx: &mut TestAppContext) {
    let (repo_dir, repo) = create_temp_git_repo();
    let mut lines: Vec<String> = Vec::new();
    lines.extend(
        [
            "<<<<<<< HEAD",
            "let a = 1;",
            "=======",
            "let a = 2;",
            ">>>>>>> branch",
        ]
        .map(String::from),
    );
    for i in 1..=60 {
        lines.push(format!("let mid_{i} = {i};"));
    }
    lines.extend(
        [
            "<<<<<<< HEAD",
            "let b = 10;",
            "=======",
            "let b = 20;",
            ">>>>>>> branch",
        ]
        .map(String::from),
    );
    fs::write(
        repo.root().join("src/conflicted.rs"),
        format!("{}\n", lines.join("\n")),
    )
    .unwrap();

    let (_sdir, app_entity, vcx) = launch_app(cx, repo_dir.path().to_path_buf());

    app_entity.update(vcx, |app, cx| {
        app.open_conflict_solver(Some("src/conflicted.rs".into()), cx);
    });
    draw_frame(vcx);

    app_entity.read_with(vcx, |app, _| {
        assert_eq!(app.conflict_overview_ruler.markers.len(), 2);
        assert_eq!(
            app.conflict_overview_ruler.markers[0].kind,
            OverviewMarkerKind::ConflictUnresolved
        );
        assert_eq!(
            app.conflict_overview_ruler.markers[1].kind,
            OverviewMarkerKind::ConflictUnresolved
        );
        assert!(
            app.conflict_overview_ruler.markers[0].start_frac
                < app.conflict_overview_ruler.markers[1].start_frac
        );
    });

    assert!(vcx.debug_bounds("conflict-solver-overview-ruler").is_some());
    click_selector(vcx, "cs-ruler-marker-1");
    app_entity.read_with(vcx, |app, _| {
        assert_eq!(app.conflict_current_idx, 1);
    });

    app_entity.update(vcx, |app, cx| {
        app.resolve_conflict_block(0, ConflictResolution::Ours, cx);
    });
    draw_frame(vcx);

    app_entity.read_with(vcx, |app, _| {
        assert_eq!(
            app.conflict_overview_ruler.markers[0].kind,
            OverviewMarkerKind::ConflictResolved
        );
        assert_eq!(
            app.conflict_overview_ruler.markers[1].kind,
            OverviewMarkerKind::ConflictUnresolved
        );
    });
}

#[test]
fn test_overview_ruler_coalesces_large_files_cheaply() {
    let mut lines = Vec::with_capacity(800);
    for i in 0..400u32 {
        lines.push(DiffLine {
            kind: DiffLineKind::Context,
            old_lineno: Some(i * 2 + 1),
            new_lineno: Some(i * 2 + 1),
            content: format!("ctx {i}"),
            has_cr: false,
            inline_spans: Vec::new(),
        });
        lines.push(DiffLine {
            kind: DiffLineKind::Addition,
            old_lineno: None,
            new_lineno: Some(i * 2 + 2),
            content: format!("add {i}"),
            has_cr: false,
            inline_spans: Vec::new(),
        });
    }
    let diff = FileDiff {
        old_path: "big.rs".into(),
        new_path: "big.rs".into(),
        is_binary: false,
        is_new_file: false,
        is_deleted_file: false,
        is_renamed: false,
        old_mode: None,
        new_mode: None,
        additions: 400,
        deletions: 0,
        total_lines: lines.len(),
        truncated: false,
        hunks: vec![DiffHunk {
            header: "@@ -1,400 +1,800 @@".into(),
            old_start: 1,
            old_lines: 400,
            new_start: 1,
            new_lines: 800,
            lines,
        }],
    };
    let ruler = compute_diff_overview_ruler(Some(&diff));
    assert!(!ruler.markers.is_empty());
    assert!(
        ruler.markers.len() <= 160,
        "large diff markers must be bounded"
    );
    for w in ruler.markers.windows(2) {
        assert!(w[0].start_frac <= w[1].start_frac);
    }
}
