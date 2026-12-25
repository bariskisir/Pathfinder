use super::helpers::{click_selector, draw, init_app};
use crate::foundation::Perspective;
use crate::git::{CommitOptions, GitRepository, SystemGitRunner, WorktreeInfo};
use crate::state::{AgentWorktreeRow, build_agent_worktree_rows};
use gpui_kit::{MouseButton, MouseDownEvent, MouseUpEvent, TestAppContext, VisualTestContext, px};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

fn init_repo_with_worktrees(base: &Path, name: &str, worktrees: &[(&str, &str)]) -> PathBuf {
    let runner = SystemGitRunner::default();
    let root = base.join(name);
    let repo = GitRepository::init(&root, Some("main"), runner).unwrap();
    repo.config_set_local("user.name", "UI Tester").unwrap();
    repo.config_set_local("user.email", "ui@pathfinder.dev").unwrap();
    repo.config_set_local("commit.gpgsign", "false").unwrap();
    repo.config_set_local("core.autocrlf", "false").unwrap();
    std::fs::write(root.join("base.txt"), format!("{name}\n")).unwrap();
    repo.stage_all().unwrap();
    repo.commit(&CommitOptions { message: format!("{name} base"), ..Default::default() }).unwrap();

    for (idx, (wt_branch, subject)) in worktrees.iter().enumerate() {
        let wt_path = base.join(format!("{name}-wt-{idx}"));
        repo.add_worktree(&wt_path, "HEAD", Some(wt_branch)).unwrap();
        let linked = GitRepository::open(&wt_path, SystemGitRunner::default()).unwrap();
        std::fs::write(wt_path.join("work.txt"), format!("{subject}\n")).unwrap();
        linked.stage_all().unwrap();
        linked.commit(&CommitOptions { message: (*subject).into(), ..Default::default() }).unwrap();
    }

    repo.root().to_path_buf()
}

fn double_click_selector(cx: &mut VisualTestContext, selector: &'static str) {
    draw(cx);
    let pos = cx.debug_bounds(selector).unwrap_or_else(|| panic!("expected `{selector}`")).center();
    cx.simulate_event(MouseDownEvent {
        button: MouseButton::Left,
        position: pos,
        click_count: 2,
        ..Default::default()
    });
    cx.simulate_event(MouseUpEvent {
        button: MouseButton::Left,
        position: pos,
        click_count: 2,
        ..Default::default()
    });
    draw(cx);
}

fn wt_info(path: &str, branch: Option<&str>) -> WorktreeInfo {
    WorktreeInfo {
        path: PathBuf::from(path),
        head_hash: Some("1111111111111111111111111111111111111111".into()),
        branch: branch.map(str::to_string),
        is_bare: false,
        is_detached: branch.is_none(),
        is_locked: false,
        lock_reason: None,
        is_prunable: false,
    }
}

#[test]
fn agent_worktree_tree_groups_nested_slash_names_and_keeps_solo_flat() {
    let trees = vec![
        wt_info("/repo", Some("main")),
        wt_info("/wt/ui-a", Some("feature/ui/a")),
        wt_info("/wt/ui-b", Some("feature/ui/b")),
        wt_info("/wt/api", Some("feature/api")),
        wt_info("/wt/solo", Some("hotfix/solo")),
        wt_info("/wt/detached-wt", None),
    ];

    let rows = build_agent_worktree_rows(&trees, &HashSet::new());
    assert_eq!(
        rows,
        vec![
            AgentWorktreeRow::Folder {
                key: "feature".into(),
                label: "feature".into(),
                depth: 0,
                expanded: true,
                descendants: vec![PathBuf::from("/wt/ui-a"), PathBuf::from("/wt/ui-b"), PathBuf::from("/wt/api"),],
            },
            AgentWorktreeRow::Folder {
                key: "feature/ui".into(),
                label: "ui".into(),
                depth: 1,
                expanded: true,
                descendants: vec![PathBuf::from("/wt/ui-a"), PathBuf::from("/wt/ui-b")],
            },
            AgentWorktreeRow::Worktree { index: 0, label: "a".into(), depth: 2, path: PathBuf::from("/wt/ui-a") },
            AgentWorktreeRow::Worktree { index: 1, label: "b".into(), depth: 2, path: PathBuf::from("/wt/ui-b") },
            AgentWorktreeRow::Worktree { index: 2, label: "api".into(), depth: 1, path: PathBuf::from("/wt/api") },
            AgentWorktreeRow::Worktree {
                index: 3,
                label: "detached-wt".into(),
                depth: 0,
                path: PathBuf::from("/wt/detached-wt"),
            },
            AgentWorktreeRow::Worktree {
                index: 4,
                label: "hotfix/solo".into(),
                depth: 0,
                path: PathBuf::from("/wt/solo"),
            },
        ]
    );

    let collapsed = HashSet::from(["feature".to_string()]);
    let collapsed_rows = build_agent_worktree_rows(&trees, &collapsed);
    assert_eq!(
        collapsed_rows,
        vec![
            AgentWorktreeRow::Folder {
                key: "feature".into(),
                label: "feature".into(),
                depth: 0,
                expanded: false,
                descendants: vec![PathBuf::from("/wt/ui-a"), PathBuf::from("/wt/ui-b"), PathBuf::from("/wt/api"),],
            },
            AgentWorktreeRow::Worktree {
                index: 0,
                label: "detached-wt".into(),
                depth: 0,
                path: PathBuf::from("/wt/detached-wt"),
            },
            AgentWorktreeRow::Worktree {
                index: 1,
                label: "hotfix/solo".into(),
                depth: 0,
                path: PathBuf::from("/wt/solo"),
            },
        ]
    );
}

#[gpui_kit::test]
fn agents_view_shows_repositories_above_worktrees_and_switches_repos(cx: &mut TestAppContext) {
    let temp = tempfile::TempDir::new().unwrap();
    let repo_a =
        init_repo_with_worktrees(temp.path(), "repo-a", &[("alpha", "alpha commit"), ("beta", "beta commit")]);
    let repo_b = init_repo_with_worktrees(temp.path(), "repo-b", &[("gamma", "gamma commit")]);
    let repo_c = init_repo_with_worktrees(temp.path(), "repo-c", &[]);

    let (_settings, _, app, vcx) = init_app(cx, Some(repo_a.clone()), false);
    app.update_in(vcx, |app, _, cx| {
        app.settings.register_repo(repo_b.clone());
        app.settings.register_repo(repo_c.clone());
        app.set_perspective(Perspective::Agents, cx);
    });
    draw(vcx);

    let repos_bounds = vcx.debug_bounds("pane-repositories").expect("Repositories pane in Agents view");
    let wt_bounds = vcx.debug_bounds("agents-worktrees").expect("Worktrees list in Agents view");
    assert!(repos_bounds.bottom() <= wt_bounds.top());
    assert!((repos_bounds.left() - wt_bounds.left()).abs() <= px(2.0));
    assert!(vcx.debug_bounds("agent-tree-0").is_some());
    assert!(vcx.debug_bounds("agent-tree-1").is_some());
    assert!(vcx.debug_bounds("agent-tree-2").is_none());

    click_selector(vcx, "agent-check-0");
    app.read_with(vcx, |app, _| {
        assert!(app.active_tab().unwrap().checked_worktrees.is_some());
    });

    double_click_selector(vcx, "repo-bm-1");
    app.read_with(vcx, |app, _| {
        assert_eq!(app.perspective, Perspective::Agents);
        let tab = app.active_tab().unwrap();
        assert_eq!(tab.repo.root().canonicalize().unwrap(), repo_b.canonicalize().unwrap());
        assert!(tab.checked_worktrees.is_none());
        assert!(tab.log_commits.iter().any(|c| c.subject == "gamma commit"));
        assert!(!tab.log_commits.iter().any(|c| c.subject == "alpha commit" || c.subject == "beta commit"));
    });
    assert!(vcx.debug_bounds("agent-tree-0").is_some());
    assert!(vcx.debug_bounds("agent-tree-1").is_none());

    double_click_selector(vcx, "repo-bm-2");
    app.read_with(vcx, |app, _| {
        assert_eq!(app.perspective, Perspective::Agents);
        let tab = app.active_tab().unwrap();
        assert_eq!(tab.repo.root().canonicalize().unwrap(), repo_c.canonicalize().unwrap());
        assert!(tab.log_graph.is_empty());
        assert!(tab.selected_commit_hash.is_none());
    });
    assert!(vcx.debug_bounds("agent-tree-0").is_none());

    click_selector(vcx, "menu-btn-Window");
    click_selector(vcx, "mi-pane-repos");
    assert!(vcx.debug_bounds("pane-repositories").is_none());
    assert!(vcx.debug_bounds("agents-worktrees").is_some());

    app.update(vcx, |app, cx| {
        app.settings.pane_visibility.repositories = true;
        cx.notify();
    });
    draw(vcx);
    let repos_restored = vcx.debug_bounds("pane-repositories").expect("Repositories pane restored");
    let wt_restored = vcx.debug_bounds("agents-worktrees").expect("Worktrees list restored");
    assert!(repos_restored.bottom() <= wt_restored.top());

    double_click_selector(vcx, "repo-bm-0");
    app.read_with(vcx, |app, _| {
        assert_eq!(app.perspective, Perspective::Agents);
        let tab = app.active_tab().unwrap();
        assert_eq!(tab.repo.root().canonicalize().unwrap(), repo_a.canonicalize().unwrap());
        assert!(tab.log_commits.iter().any(|c| c.subject == "alpha commit"));
        assert!(tab.log_commits.iter().any(|c| c.subject == "beta commit"));
    });
    assert!(vcx.debug_bounds("agent-tree-0").is_some());
    assert!(vcx.debug_bounds("agent-tree-1").is_some());
}

#[gpui_kit::test]
fn agents_view_groups_worktree_folders_and_toggles_group_checkbox(cx: &mut TestAppContext) {
    let temp = tempfile::TempDir::new().unwrap();
    let repo_root = init_repo_with_worktrees(
        temp.path(),
        "grouped-repo",
        &[("feature/a", "feat a"), ("feature/b", "feat b"), ("other", "other work")],
    );

    let (_settings, _, app, vcx) = init_app(cx, Some(repo_root), false);
    app.update_in(vcx, |app, _, cx| {
        app.set_perspective(Perspective::Agents, cx);
    });
    draw(vcx);

    let folder_bounds = vcx.debug_bounds("agent-folder-feature").expect("feature folder row");
    let folder_check = vcx.debug_bounds("agent-folder-check-feature").expect("feature folder check");
    let tree0_bounds = vcx.debug_bounds("agent-tree-0").expect("feature/a row");
    let check0_bounds = vcx.debug_bounds("agent-check-0").expect("feature/a check");
    assert!(vcx.debug_bounds("agent-tree-1").is_some());
    assert!(vcx.debug_bounds("agent-tree-2").is_some());
    assert!(check0_bounds.left() > folder_check.left());
    assert!(tree0_bounds.top() >= folder_bounds.bottom());

    click_selector(vcx, "agent-folder-check-feature");
    assert!(vcx.debug_bounds("agent-tree-0").is_some());
    assert!(vcx.debug_bounds("agent-tree-1").is_some());
    app.read_with(vcx, |app, _| {
        let tab = app.active_tab().unwrap();
        assert!(tab.log_commits.iter().any(|c| c.subject == "other work"));
        assert!(!tab.log_commits.iter().any(|c| c.subject == "feat a" || c.subject == "feat b"));
    });

    click_selector(vcx, "agent-check-0");
    app.read_with(vcx, |app, _| {
        let tab = app.active_tab().unwrap();
        assert!(tab.log_commits.iter().any(|c| c.subject == "feat a"));
        assert!(tab.log_commits.iter().any(|c| c.subject == "other work"));
        assert!(!tab.log_commits.iter().any(|c| c.subject == "feat b"));
    });

    click_selector(vcx, "agent-folder-check-feature");
    app.read_with(vcx, |app, _| {
        let tab = app.active_tab().unwrap();
        assert!(tab.checked_worktrees.is_none());
        assert!(tab.log_commits.iter().any(|c| c.subject == "feat a"));
        assert!(tab.log_commits.iter().any(|c| c.subject == "feat b"));
        assert!(tab.log_commits.iter().any(|c| c.subject == "other work"));
    });

    click_selector(vcx, "agent-folder-feature");
    assert!(vcx.debug_bounds("agent-folder-feature").is_some());
    assert!(vcx.debug_bounds("agent-folder-check-feature").is_some());
    assert!(vcx.debug_bounds("agent-tree-0").is_some());
    assert!(vcx.debug_bounds("agent-tree-1").is_none());

    click_selector(vcx, "agent-folder-check-feature");
    app.read_with(vcx, |app, _| {
        let tab = app.active_tab().unwrap();
        assert!(tab.log_commits.iter().any(|c| c.subject == "other work"));
        assert!(!tab.log_commits.iter().any(|c| c.subject == "feat a" || c.subject == "feat b"));
    });

    click_selector(vcx, "agent-folder-feature");
    assert!(vcx.debug_bounds("agent-tree-0").is_some());
    assert!(vcx.debug_bounds("agent-tree-1").is_some());
    assert!(vcx.debug_bounds("agent-tree-2").is_some());
}
