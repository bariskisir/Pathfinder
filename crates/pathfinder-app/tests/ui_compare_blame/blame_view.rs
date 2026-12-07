use super::common::{create_temp_git_repo, double_click_selector, draw_frame, launch_app};
use gpui_kit::TestAppContext;
use pathfinder_app::state::{ActiveModal, ActiveSpecialView};
use pathfinder_app::ui::views::blame::blame_row_meta;
use pathfinder_git::CommitOptions;
use std::fs;

#[gpui_kit::test]
fn test_blame_consecutive_runs_and_double_click_opens_commit_details(cx: &mut TestAppContext) {
    let (repo_dir, repo) = create_temp_git_repo();

    // Commit 1 writes 3 lines.
    fs::write(
        repo.root().join("src/story.rs"),
        "fn a() {}\nfn b() {}\nfn c() {}\n",
    )
    .unwrap();
    repo.stage_files(&["src/story.rs".to_string()]).unwrap();
    repo.commit(&CommitOptions {
        message: "first story commit".into(),
        ..Default::default()
    })
    .unwrap();

    // Commit 2 appends 2 consecutive lines (lines 4-5) so we have two runs: [0,1,2] and [3,4].
    fs::write(
        repo.root().join("src/story.rs"),
        "fn a() {}\nfn b() {}\nfn c() {}\nfn d() {}\nfn e() {}\n",
    )
    .unwrap();
    repo.stage_files(&["src/story.rs".to_string()]).unwrap();
    repo.commit(&CommitOptions {
        message: "second story commit".into(),
        ..Default::default()
    })
    .unwrap();

    let (_sdir, app_entity, vcx) = launch_app(cx, repo_dir.path().to_path_buf());

    app_entity.update(vcx, |app, cx| {
        app.open_blame(Some("src/story.rs".into()), None, cx);
    });
    draw_frame(vcx);

    // Verify commit id / author / date appear ONLY on the first line of each consecutive run.
    let (hash_run1, hash_run2) = app_entity.read_with(vcx, |app, _| {
        if let ActiveSpecialView::Blame { lines, .. } = &app.active_tab().unwrap().special_view {
            assert_eq!(lines.len(), 5);
            let m0 = blame_row_meta(lines, 0);
            let m1 = blame_row_meta(lines, 1);
            let m2 = blame_row_meta(lines, 2);
            let m3 = blame_row_meta(lines, 3);
            let m4 = blame_row_meta(lines, 4);

            assert!(m0.is_run_start);
            assert!(!m0.short_hash.is_empty());
            assert_eq!(m0.author, "UI Tester");
            assert_eq!(
                m0.date.len(),
                10,
                "expected YYYY-MM-DD date, got {}",
                m0.date
            );

            assert!(
                !m1.is_run_start
                    && m1.short_hash.is_empty()
                    && m1.author.is_empty()
                    && m1.date.is_empty()
            );
            assert!(
                !m2.is_run_start
                    && m2.short_hash.is_empty()
                    && m2.author.is_empty()
                    && m2.date.is_empty()
            );

            assert!(m3.is_run_start);
            assert!(!m3.short_hash.is_empty());
            assert_eq!(m3.author, "UI Tester");
            assert_eq!(m3.date.len(), 10);

            assert!(
                !m4.is_run_start
                    && m4.short_hash.is_empty()
                    && m4.author.is_empty()
                    && m4.date.is_empty()
            );
            (lines[0].commit_hash.clone(), lines[3].commit_hash.clone())
        } else {
            panic!("expected ActiveSpecialView::Blame");
        }
    });
    assert_ne!(hash_run1, hash_run2);

    // Verify rendered tree reflects run starts on indices 0 and 3 only (blank on 1, 2, 4).
    assert!(vcx.debug_bounds("bl-run-start-0").is_some());
    assert!(vcx.debug_bounds("bl-run-start-1").is_none());
    assert!(vcx.debug_bounds("bl-run-start-2").is_none());
    assert!(vcx.debug_bounds("bl-run-start-3").is_some());
    assert!(vcx.debug_bounds("bl-run-start-4").is_none());

    // Double-clicking a blame line (even a repeated line in a run) opens that commit's details.
    double_click_selector(vcx, "bl-line-4");
    app_entity.read_with(vcx, |app, _| match &app.modal {
        ActiveModal::CommitInspector { hash, .. } => assert_eq!(hash, &hash_run2),
        other => panic!("expected ActiveModal::CommitInspector, got {other:?}"),
    });
}
