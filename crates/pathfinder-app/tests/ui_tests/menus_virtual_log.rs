use super::common::prelude::*;

use std::path::Path;

pub fn verify_context_and_virtual_log(
    app_entity: &Entity<PathFinderApp>,
    repo_path: &Path,
    cx: &mut VisualTestContext,
) {
    // 8. Verify right-click context menus + popups + async directory stage/stash-branch
    let head_hash = app_entity.read_with(cx, |app, _| {
        app.active_tab().unwrap().journal[0].commit.hash.clone()
    });
    for target in [
        ContextMenuTarget::Repository {
            path: repo_path.to_path_buf(),
            name: "repo".into(),
            is_open: true,
            favorite: false,
        },
        ContextMenuTarget::File {
            path: "src/main.rs".into(),
            is_staged: false,
            is_unstaged: true,
            is_untracked: false,
            is_conflict: false,
        },
        ContextMenuTarget::Commit {
            hash: head_hash.clone(),
            short_hash: head_hash[..7].to_string(),
            subject: "feat: second commit".into(),
        },
    ] {
        app_entity.update(cx, |app, cx| {
            app.open_context_menu(target, point(px(180.0), px(200.0)), cx);
        });
        cx.update(|window, cx| {
            window.draw(cx).clear(cx);
        });
    }
    app_entity.update(cx, |app, cx| {
        app.close_context_menu(cx);
        app.stage_directory("src", cx);
    });
    cx.run_until_parked();
    assert!(
        app_entity.read_with(cx, |app, _| app.active_tab().unwrap().status.staged_count()
            >= 1)
    );

    app_entity.update(cx, |app, cx| {
        app.unstage_directory("src", cx);
    });
    cx.run_until_parked();
    assert_eq!(
        app_entity.read_with(cx, |app, _| app.active_tab().unwrap().status.staged_count()),
        0
    );

    app_entity.update(cx, |app, cx| {
        app.branch_from_stash("from-stash-br", "stash@{0}", cx);
    });
    cx.run_until_parked();
    app_entity.read_with(cx, |app, _| {
        assert_eq!(
            app.active_tab().unwrap().status.branch.head_name.as_deref(),
            Some("from-stash-br")
        );
    });

    // 9. Virtualized 5,000-commit stress test in LogGraph & Workflow perspectives!
    app_entity.update(cx, |app, cx| {
        let mut synthetic: Vec<CommitEntry> = Vec::with_capacity(5000);
        for i in 0..5000usize {
            let hash = format!("{i:040x}");
            let parents = if i + 1 < 5000 {
                vec![format!("{:040x}", i + 1)]
            } else {
                Vec::new()
            };
            synthetic.push(CommitEntry {
                hash,
                short_hash: format!("{i:07x}"),
                parents,
                author_name: "Benchmark".into(),
                author_email: "bench@pathfinder.dev".into(),
                author_timestamp: 1_700_000_000 - (i as i64) * 60,
                subject: format!("commit #{i} in large repository"),
                body: String::new(),
                refs: Vec::new(),
                unpushed: false,
            });
        }
        let graph = compute_commit_graph(synthetic.clone());
        if let Some(tab) = app.active_tab_mut() {
            tab.set_log_data(synthetic, graph, true, Some(10_000));
        }
        app.perspective = Perspective::LogGraph;
        cx.notify();
    });

    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    app_entity.update(cx, |app, cx| {
        if let Some(tab) = app.active_tab() {
            tab.log_scroll_handle
                .scroll_to_item(2500, ScrollStrategy::Center);
        }
        cx.notify();
    });
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });

    // Also render Workflow perspective with the 5,000-commit virtualized graph
    app_entity.update(cx, |app, cx| {
        app.perspective = Perspective::Workflow;
        cx.notify();
    });
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });

    app_entity.read_with(cx, |app, _| {
        assert_eq!(app.active_tab().unwrap().log_graph.len(), 5000);
        assert_eq!(app.active_tab().unwrap().log_row_sizes.len(), 5000);
    });
}
