use super::common::prelude::*;

#[gpui_kit::test]
fn test_large_repo_performance_2000_files_1000_branches_5000_commits(cx: &mut TestAppContext) {
    let (repo_dir, _repo) = create_temp_git_repo();
    let settings_dir = TempDir::new().unwrap();
    let settings_path = settings_dir.path().join("settings.json");

    cx.update(|cx| {
        gpui_kit::init(cx);
        pathfinder_app::actions::bind_shortcuts(cx);
    });
    let (app_entity, cx) = cx.add_window_view(|window, cx| {
        let mut settings = AppSettings::default();
        settings.updates.auto_check_on_startup = false;
        PathFinderApp::new(
            settings,
            settings_path,
            Some(repo_dir.path().to_path_buf()),
            window,
            cx,
        )
    });
    cx.run_until_parked();

    // Populate synthetic large repository: 2,000 changed files + 800 branches + 200 tags + 5,000 commits
    app_entity.update(cx, |app, cx| {
        let tab = app.active_tab_mut().unwrap();
        let mut entries = Vec::with_capacity(2000);
        for i in 0..2000usize {
            entries.push(FileStatusEntry {
                path: format!("packages/pkg_{}/src/file_{i}.rs", i % 40),
                orig_path: None,
                index: if i % 3 == 0 {
                    FileChangeKind::Modified
                } else {
                    FileChangeKind::Unmodified
                },
                worktree: FileChangeKind::Modified,
                is_conflict: false,
                conflict_code: None,
                is_submodule: false,
                submodule: None,
                size_bytes: Some(2048),
                modified_unix: Some(1_700_000_000),
            });
        }
        tab.status.entries = entries;
        tab.status_revision = tab.status_revision.wrapping_add(1);

        let mut branches = Vec::with_capacity(800);
        for i in 0..800usize {
            let is_remote = i >= 400;
            branches.push(BranchInfo {
                name: if is_remote {
                    format!("origin/branch-{i}")
                } else {
                    format!("feature/branch-{i}")
                },
                full_ref: format!("refs/heads/branch-{i}"),
                is_remote,
                is_current: i == 0,
                upstream: None,
                ahead: i % 3,
                behind: i % 2,
                commit_hash: format!("{i:040x}"),
                commit_subject: format!("branch tip {i}"),
            });
        }
        tab.branches = Rc::new(branches);
        tab.branches_revision = tab.branches_revision.wrapping_add(1);

        let mut tags = Vec::with_capacity(200);
        for i in 0..200usize {
            tags.push(TagInfo {
                name: format!("v1.{i}.0"),
                target_hash: format!("{i:040x}"),
                is_annotated: i % 2 == 0,
                message: format!("release {i}"),
                tagger_date: "2026-01-01".into(),
            });
        }
        tab.tags = Rc::new(tags);

        let mut commits = Vec::with_capacity(5000);
        for i in 0..5000usize {
            commits.push(CommitEntry {
                hash: format!("{i:040x}"),
                short_hash: format!("{i:07x}"),
                parents: if i + 1 < 5000 {
                    vec![format!("{:040x}", i + 1)]
                } else {
                    Vec::new()
                },
                author_name: "Large Repo".into(),
                author_email: "large@pf.dev".into(),
                author_timestamp: 1_700_000_000 - (i as i64) * 30,
                subject: format!("commit {i}"),
                body: String::new(),
                refs: Vec::new(),
                unpushed: false,
            });
        }
        let graph = compute_commit_graph(commits.clone());
        tab.set_log_data(commits, graph, true, Some(25_000));
        cx.notify();
    });

    // Measure virtualized frame renders across ALL 3 perspectives
    for perspective in [
        Perspective::WorkingTree,
        Perspective::Workflow,
        Perspective::LogGraph,
    ] {
        app_entity.update(cx, |app, cx| {
            app.set_perspective(perspective, cx);
        });
        let start = Instant::now();
        cx.update(|window, cx| {
            window.draw(cx).clear(cx);
        });
        let elapsed = start.elapsed();
        assert!(
            elapsed.as_secs_f32() < 3.0,
            "Large-repo frame render in {perspective:?} took too long: {elapsed:?}"
        );
    }

    // Scroll virtualized files & branches lists smoothly to the middle of 2000 files / 1000 refs
    app_entity.update(cx, |app, cx| {
        app.set_perspective(Perspective::WorkingTree, cx);
        if let Some(tab) = app.active_tab() {
            tab.files_scroll_handle
                .scroll_to_item(1000, ScrollStrategy::Center);
            tab.branches_scroll_handle
                .scroll_to_item(500, ScrollStrategy::Center);
        }
        cx.notify();
    });
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
}
