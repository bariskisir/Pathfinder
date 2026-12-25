use super::helpers::{click_selector, draw, init_app};
use crate::foundation::Perspective;
use crate::git::{CommitOptions, GitRepository, SystemGitRunner};
use crate::state::BranchListRow;
use gpui_kit::{MouseButton, MouseDownEvent, MouseUpEvent, TestAppContext, VisualTestContext};
use std::path::{Path, PathBuf};

fn init_grouped_worktree_repo(base: &Path, name: &str) -> (PathBuf, Vec<(String, PathBuf, String)>) {
    let runner = SystemGitRunner::default();
    let root = base.join(name);
    let repo = GitRepository::init(&root, Some("main"), runner).unwrap();
    repo.config_set_local("user.name", "UI Tester").unwrap();
    repo.config_set_local("user.email", "ui@pathfinder.dev").unwrap();
    repo.config_set_local("commit.gpgsign", "false").unwrap();
    repo.config_set_local("core.autocrlf", "false").unwrap();
    std::fs::write(root.join("base.txt"), "base\n").unwrap();
    repo.stage_all().unwrap();
    repo.commit(&CommitOptions { message: "base".into(), ..Default::default() }).unwrap();

    let mut created = Vec::new();
    for (idx, (branch, subject, dirty)) in
        [("feature/a", "feat a", true), ("feature/b", "feat b", false), ("other", "other work", false)]
            .into_iter()
            .enumerate()
    {
        let wt_path = base.join(format!("{name}-wt-{idx}"));
        repo.add_worktree(&wt_path, "HEAD", Some(branch)).unwrap();
        let linked = GitRepository::open(&wt_path, SystemGitRunner::default()).unwrap();
        std::fs::write(wt_path.join("work.txt"), format!("{subject}\n")).unwrap();
        linked.stage_all().unwrap();
        let hash = linked.commit(&CommitOptions { message: subject.into(), ..Default::default() }).unwrap();
        if dirty {
            std::fs::write(wt_path.join("dirty.txt"), "uncommitted\n").unwrap();
        }
        created.push((branch.to_string(), linked.root().to_path_buf(), hash));
    }

    (repo.root().to_path_buf(), created)
}

fn right_click_selector(cx: &mut VisualTestContext, selector: &'static str) {
    draw(cx);
    let pos = cx.debug_bounds(selector).unwrap_or_else(|| panic!("expected `{selector}`")).center();
    cx.simulate_event(MouseDownEvent {
        button: MouseButton::Right,
        position: pos,
        click_count: 1,
        ..Default::default()
    });
    cx.simulate_event(MouseUpEvent {
        button: MouseButton::Right,
        position: pos,
        click_count: 1,
        ..Default::default()
    });
    draw(cx);
}

#[gpui_kit::test]
fn agents_worktree_badges_jump_to_head_and_normalization(cx: &mut TestAppContext) {
    let temp = tempfile::TempDir::new().unwrap();
    let (repo_root, wts) = init_grouped_worktree_repo(temp.path(), "badges-repo");
    let other_hash = wts[2].2.clone();

    let (_settings, _, app, vcx) = init_app(cx, Some(repo_root), false);
    app.update_in(vcx, |app, _, cx| {
        app.set_perspective(Perspective::Agents, cx);
    });
    draw(vcx);

    assert!(vcx.debug_bounds("agent-tree-dirty-0").is_some());
    assert!(vcx.debug_bounds("agent-tree-ahead-0").is_some());
    assert!(vcx.debug_bounds("agent-tree-dirty-1").is_none());
    assert!(vcx.debug_bounds("agent-tree-ahead-1").is_some());

    click_selector(vcx, "agent-tree-2");
    app.read_with(vcx, |app, _| {
        assert_eq!(app.active_tab().unwrap().selected_commit_hash.as_deref(), Some(other_hash.as_str()));
    });

    click_selector(vcx, "agent-check-0");
    app.read_with(vcx, |app, _| {
        assert!(app.active_tab().unwrap().checked_worktrees.is_some());
    });
    click_selector(vcx, "agent-check-0");
    app.read_with(vcx, |app, _| {
        assert!(app.active_tab().unwrap().checked_worktrees.is_none());
    });

    click_selector(vcx, "agent-check-0");
    app.update_in(vcx, |app, _, cx| {
        app.set_perspective(Perspective::WorkingTree, cx);
    });
    draw(vcx);
    app.update_in(vcx, |app, _, cx| {
        app.set_perspective(Perspective::Agents, cx);
    });
    draw(vcx);
    app.read_with(vcx, |app, _| {
        let tab = app.active_tab().unwrap();
        assert!(tab.checked_worktrees.is_some());
        assert!(!tab.log_commits.iter().any(|c| c.subject == "feat a"));
        assert!(tab.log_commits.iter().any(|c| c.subject == "feat b"));
    });
}

#[gpui_kit::test]
fn agents_worktree_context_menus_isolate_lock_and_empty_state(cx: &mut TestAppContext) {
    let temp = tempfile::TempDir::new().unwrap();
    let (repo_root, wts) = init_grouped_worktree_repo(temp.path(), "ctx-repo");
    let empty_root = temp.path().join("empty-repo");
    let empty_repo = GitRepository::init(&empty_root, Some("main"), SystemGitRunner::default()).unwrap();
    empty_repo.config_set_local("user.name", "UI Tester").unwrap();
    empty_repo.config_set_local("user.email", "ui@pathfinder.dev").unwrap();
    std::fs::write(empty_root.join("a.txt"), "a\n").unwrap();
    empty_repo.stage_all().unwrap();
    empty_repo.commit(&CommitOptions { message: "empty base".into(), ..Default::default() }).unwrap();

    let (_settings, _, app, vcx) = init_app(cx, Some(repo_root), false);
    app.update_in(vcx, |app, _, cx| {
        app.set_perspective(Perspective::Agents, cx);
    });
    draw(vcx);

    right_click_selector(vcx, "agent-tree-0");
    for sel in ["ctx-wt-isolate", "ctx-wt-open", "ctx-wt-lock", "ctx-wt-remove", "ctx-wt-merge"] {
        assert!(vcx.debug_bounds(sel).is_some(), "missing `{sel}`");
    }
    click_selector(vcx, "ctx-wt-isolate");
    app.read_with(vcx, |app, _| {
        let tab = app.active_tab().unwrap();
        assert_eq!(tab.checked_worktrees.as_ref().map(std::collections::HashSet::len), Some(1));
        assert!(tab.log_commits.iter().any(|c| c.subject == "feat a"));
        assert!(!tab.log_commits.iter().any(|c| c.subject == "feat b" || c.subject == "other work"));
    });

    right_click_selector(vcx, "agent-folder-feature");
    for sel in ["ctx-wtf-isolate", "ctx-wtf-select-all", "ctx-wtf-deselect-all", "ctx-wtf-collapse-all"] {
        assert!(vcx.debug_bounds(sel).is_some(), "missing `{sel}`");
    }
    click_selector(vcx, "ctx-wtf-isolate");
    app.read_with(vcx, |app, _| {
        let tab = app.active_tab().unwrap();
        assert_eq!(tab.checked_worktrees.as_ref().map(std::collections::HashSet::len), Some(2));
        assert!(tab.log_commits.iter().any(|c| c.subject == "feat a"));
        assert!(tab.log_commits.iter().any(|c| c.subject == "feat b"));
        assert!(!tab.log_commits.iter().any(|c| c.subject == "other work"));
    });

    right_click_selector(vcx, "agent-tree-0");
    click_selector(vcx, "ctx-wt-lock");
    assert!(vcx.debug_bounds("agent-tree-locked-0").is_some());

    right_click_selector(vcx, "agent-tree-0");
    click_selector(vcx, "ctx-wt-remove");
    app.read_with(vcx, |app, _| {
        assert!(app.context_menu.is_some());
        assert_eq!(app.active_tab().unwrap().worktrees.len(), 4);
    });
    click_selector(vcx, "ctx-wt-lock");
    assert!(vcx.debug_bounds("agent-tree-locked-0").is_none());

    app.update_in(vcx, |app, _, cx| {
        app.set_perspective(Perspective::LogGraph, cx);
    });
    draw(vcx);
    app.update(vcx, |app, _| {
        let cat = app.catalog.clone();
        let tab = app.active_tab_mut().unwrap();
        let (rows, _, _) = tab.get_filtered_branches("", true, &cat);
        assert!(rows.iter().any(|r| {
            matches!(r, BranchListRow::Folder { key, expanded: false, .. } if key == "worktrees:feature")
        }));
        assert_eq!(rows.iter().filter(|r| matches!(r, BranchListRow::Worktree { .. })).count(), 1);
        tab.toggle_branch_folder("worktrees:feature");
        let (rows, _, _) = tab.get_filtered_branches("", true, &cat);
        assert!(rows.iter().any(|r| {
            matches!(r, BranchListRow::Folder { key, expanded: true, .. } if key == "worktrees:feature")
        }));
        assert_eq!(rows.iter().filter(|r| matches!(r, BranchListRow::Worktree { .. })).count(), 3);
        let _ = &wts;
    });

    app.update_in(vcx, |app, _, cx| {
        app.set_perspective(Perspective::Agents, cx);
        app.open_repository_path(empty_repo.root().to_path_buf(), cx).unwrap();
    });
    draw(vcx);
    assert!(vcx.debug_bounds("agents-worktrees-empty").is_some());
}
