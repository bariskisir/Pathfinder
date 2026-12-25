use super::helpers::{click_selector, create_bare_and_amended_clone, draw, init_app};
use crate::foundation::Perspective;
use crate::git::{GitRepository, SystemGitRunner};
use gpui_kit::TestAppContext;

#[gpui_kit::test]
fn custom_shortcut_opens_agents_and_filters_linked_worktrees(cx: &mut TestAppContext) {
    let (temp, _, work, published, local) = create_bare_and_amended_clone();
    let repo = GitRepository::open(&work, SystemGitRunner::default()).unwrap();
    assert!(repo.ensure_rewrite_allowed(&published, false).is_err());
    assert!(repo.ensure_rewrite_allowed("missing-revision", false).is_err());
    repo.ensure_rewrite_allowed(&local, false).unwrap();
    repo.ensure_rewrite_allowed(&published, true).unwrap();
    for name in ["alpha", "beta"] {
        let path = temp.path().join(name);
        repo.add_worktree(&path, "HEAD", Some(name)).unwrap();
        let linked = GitRepository::open(&path, SystemGitRunner::default()).unwrap();
        std::fs::write(path.join("file.txt"), name).unwrap();
        linked.stage_all().unwrap();
        linked.commit(&crate::git::CommitOptions { message: name.into(), ..Default::default() }).unwrap();
    }
    let (_settings, _, app, vcx) = init_app(cx, Some(work.clone()), false);
    app.update_in(vcx, |app, _, cx| {
        app.settings.custom_shortcuts.insert("view.agents".into(), "Ctrl+Shift+9".into());
        app.settings.custom_shortcuts.insert("view.workflow".into(), "Ctrl+Shift+8".into());
        app.set_perspective(Perspective::WorkingTree, cx);
    });
    draw(vcx);
    vcx.simulate_keystrokes("alt-3");
    draw(vcx);
    app.read_with(vcx, |app, _| assert_eq!(app.perspective, Perspective::WorkingTree));
    vcx.simulate_keystrokes("ctrl-shift-9");
    draw(vcx);
    app.read_with(vcx, |app, _| {
        assert_eq!(app.perspective, Perspective::Agents);
        assert_eq!(app.active_tab().unwrap().log_graph.len(), 3);
    });
    assert!(vcx.debug_bounds("agent-tree-2").is_none());
    assert!(vcx.debug_bounds("log-scope-all").is_none());
    let row = vcx.debug_bounds("agent-tree-1").unwrap();
    assert!(row.size.height <= gpui_kit::px(28.0));
    let card = vcx.debug_bounds("lg-commit-card").unwrap();
    assert!(card.size.height <= gpui_kit::px(110.0));
    let sha = vcx.debug_bounds("lg-commit-sha-copy").unwrap();
    let parent = vcx.debug_bounds("lg-parent-0").unwrap();
    assert!((sha.center().y - parent.center().y).abs() <= gpui_kit::px(2.0));
    assert!(parent.left() >= sha.right());
    click_selector(vcx, "agent-check-all");
    click_selector(vcx, "agent-tree-1");
    app.read_with(vcx, |a, _| assert!(a.active_tab().unwrap().log_graph.is_empty()));
    click_selector(vcx, "agent-check-0");
    app.read_with(vcx, |a, _| {
        let tab = a.active_tab().unwrap();
        assert_eq!(tab.log_commits.len(), 2);
        assert_eq!(tab.log_commits[0].subject, "alpha");
    });
    click_selector(vcx, "agent-check-1");
    app.read_with(vcx, |a, _| assert_eq!(a.active_tab().unwrap().log_commits.len(), 3));
    click_selector(vcx, "agent-check-0");
    app.update(vcx, crate::state::PathFinderApp::refresh_active_repo);
    draw(vcx);
    app.read_with(vcx, |a, _| {
        let tab = a.active_tab().unwrap();
        assert_eq!(tab.log_commits.len(), 2);
        assert_eq!(tab.log_commits[0].subject, "beta");
    });
    click_selector(vcx, "agent-check-1");
    app.update(vcx, crate::state::PathFinderApp::refresh_active_repo);
    draw(vcx);
    app.read_with(vcx, |a, _| {
        let tab = a.active_tab().unwrap();
        assert_eq!(tab.repo.root().canonicalize().unwrap(), work.canonicalize().unwrap());
        assert!(tab.log_graph.is_empty());
        assert!(tab.selected_commit_hash.is_none());
        assert!(tab.selected_commit_files.is_empty());
        assert!(tab.selected_commit_diffs.is_empty());
    });
    click_selector(vcx, "agent-check-all");
    app.read_with(vcx, |app, _| assert_eq!(app.active_tab().unwrap().log_graph.len(), 3));
    app.update(vcx, |a, cx| a.set_perspective(Perspective::LogGraph, cx));
    draw(vcx);
    app.update(vcx, |a, _| {
        let cat = a.catalog.clone();
        let tab = a.active_tab_mut().unwrap();
        let (rows, _, _) = tab.get_filtered_branches("", true, &cat);
        use crate::state::BranchListRow;
        assert_eq!(rows.iter().filter(|row| matches!(row, BranchListRow::Worktree { .. })).count(), 2);
        assert_eq!(rows.iter().filter(|row| matches!(row, BranchListRow::LocalBranch { .. })).count(), 1);
        let (rows, _, _) = tab.get_filtered_branches("", false, &cat);
        assert!(!rows.iter().any(|row| matches!(row, BranchListRow::Worktree { .. })));
    });
}

#[gpui_kit::test]
fn closing_a_repository_discards_its_pending_callback(cx: &mut TestAppContext) {
    let (_temp, _, work, _, _) = create_bare_and_amended_clone();
    let (_settings, _, app, vcx) = init_app(cx, Some(work.clone()), false);
    app.update(vcx, |app, cx| {
        app.run_async_git_op_with_callback(
            "checking",
            "",
            |_| Ok(()),
            Some(Box::new(|_, _| panic!("closed tab callback executed"))),
            cx,
        );
        app.close_tab(0, cx);
        app.open_repository_path(work, cx).unwrap();
    });
    draw(vcx);
    app.read_with(vcx, |app, _| assert_eq!(app.active_jobs, 0));
}
