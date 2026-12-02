use super::common::prelude::*;

pub fn verify_prev_first_unload_workflow_and_browse(
    app_entity: &Entity<PathFinderApp>,
    cx: &mut VisualTestContext,
) {
    // 6. Click REAL `log-page-prev` (back to 100) then `log-page-first` (back to 0)
    let prev_btn = cx
        .debug_bounds("log-page-prev")
        .expect("LogGraph must render Prev 100 paging button");
    cx.simulate_mouse_move(prev_btn.center(), None, Default::default());
    cx.simulate_click(prev_btn.center(), Default::default());
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    app_entity.read_with(cx, |app, _| {
        let tab = app.active_tab().unwrap();
        assert_eq!(tab.log_page_offset, 100);
        assert_eq!(tab.log_commits.len(), 100);
    });

    let first_btn = cx
        .debug_bounds("log-page-first")
        .expect("LogGraph must render First page button");
    cx.simulate_mouse_move(first_btn.center(), None, Default::default());
    cx.simulate_click(first_btn.center(), Default::default());
    cx.run_until_parked();
    app_entity.read_with(cx, |app, _| {
        assert_eq!(app.active_tab().unwrap().log_page_offset, 0);
    });

    // 7. Switch back to WorkingTree -> LogGraph buffers MUST be unloaded completely!
    app_entity.update(cx, |app, cx| {
        app.set_perspective(Perspective::WorkingTree, cx);
    });
    cx.run_until_parked();
    app_entity.read_with(cx, |app, _| {
        let tab = app.active_tab().unwrap();
        assert!(
            tab.log_commits.is_empty(),
            "Switching back to WorkingTree must release log_commits"
        );
        assert!(
            tab.log_graph.is_empty(),
            "Switching back to WorkingTree must release log_graph"
        );
    });

    // 8. Switch to Workflow -> freshly loads page 1 (100 commits) + lazy Reflog tab load
    app_entity.update(cx, |app, cx| {
        app.set_perspective(Perspective::Workflow, cx);
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    app_entity.read_with(cx, |app, _| {
        let tab = app.active_tab().unwrap();
        assert_eq!(tab.log_page_offset, 0);
        assert_eq!(tab.log_commits.len(), 100);
        assert!(tab.reflog_entries.is_empty());
    });
    assert!(cx.debug_bounds("wf-page-next").is_some());

    app_entity.update(cx, |app, cx| {
        if let Some(tab) = app.active_tab_mut() {
            tab.workflow_nav_tab = WorkflowNavTab::Reflog;
        }
        app.load_workflow_reflog_async(cx);
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    assert!(
        app_entity.read_with(cx, |app, _| !app
            .active_tab()
            .unwrap()
            .reflog_entries
            .is_empty()),
        "Lazy Reflog load in Workflow must populate reflog entries"
    );

    // 9. Verify Browse buttons exist across all file/folder dialogs
    let browse_checks: Vec<(ActiveModal, &'static str)> = vec![
        (ActiveModal::InitRepo, "init-browse-dir"),
        (
            ActiveModal::ScanRepos {
                found: Vec::new(),
                selected: Vec::new(),
                target_group: "Repositories".into(),
            },
            "scan-browse-dir",
        ),
        (ActiveModal::WorktreesManager, "worktree-browse-dir"),
        (
            ActiveModal::SaveCommitFileAs {
                hash: "HEAD".into(),
                path: "src/rev.rs".into(),
            },
            "save-as-browse-file",
        ),
        (ActiveModal::PatchDialog, "patch-browse-file"),
        (ActiveModal::CreateArchive, "archive-browse-file"),
        (ActiveModal::BundleDialog, "bundle-browse-file"),
    ];
    for (modal, browse_id) in browse_checks {
        app_entity.update(cx, |app, cx| {
            app.modal = modal;
            cx.notify();
        });
        cx.update(|window, cx| {
            window.draw(cx).clear(cx);
        });
        assert!(
            cx.debug_bounds(browse_id).is_some(),
            "Modal browse button `{browse_id}` must render clickable bounds"
        );
    }
}
