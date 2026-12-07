use super::common::prelude::*;

fn setup_repo_with_bare_remote() -> (
    TempDir,
    std::path::PathBuf,
    std::path::PathBuf,
    GitRepository,
) {
    let dir = TempDir::new().unwrap();
    let runner = SystemGitRunner::new(None, OutputLog::new());
    let bare = dir.path().join("remote.git");
    fs::create_dir_all(&bare).unwrap();
    runner
        .run(&GitCommandSpec::new(&bare, ["init", "--bare"]))
        .unwrap();

    let work = dir.path().join("work");
    let repo = GitRepository::init(&work, Some("main"), runner).unwrap();
    repo.config_set_local("user.name", "UI Tester").unwrap();
    repo.config_set_local("user.email", "ui@pathfinder.dev")
        .unwrap();
    repo.config_set_local("commit.gpgsign", "false").unwrap();
    repo.config_set_local("core.autocrlf", "false").unwrap();
    repo.add_remote("origin", bare.to_str().unwrap()).unwrap();

    fs::create_dir_all(work.join("src")).unwrap();
    fs::write(work.join("src/main.rs"), "fn main() {}\n").unwrap();
    repo.stage_files(&["src/main.rs".to_string()]).unwrap();
    repo.commit(&CommitOptions {
        message: "initial".to_string(),
        ..Default::default()
    })
    .unwrap();
    repo.push(&PushOptions {
        remote: Some("origin".to_string()),
        refspec: Some("main".to_string()),
        set_upstream: true,
        ..Default::default()
    })
    .unwrap();
    (dir, bare, work, repo)
}

#[gpui_kit::test]
fn test_audit_regressions_diff_fallback_branch_publish_force_push_and_staged_discard(
    cx: &mut TestAppContext,
) {
    let (_dir, bare, work, repo) = setup_repo_with_bare_remote();
    let settings_dir = TempDir::new().unwrap();
    let settings_path = settings_dir.path().join("settings.json");

    // Prepare purely staged file, unstaged modified file, and untracked file
    fs::write(work.join("staged_only.txt"), "staged content\n").unwrap();
    repo.stage_files(&["staged_only.txt".to_string()]).unwrap();
    fs::write(
        work.join("src/main.rs"),
        "fn main() { println!(\"hi\"); }\n",
    )
    .unwrap();
    fs::write(work.join("brand_new.txt"), "untracked line\n").unwrap();

    cx.update(|cx| {
        gpui_kit::init(cx);
        pathfinder_app::actions::bind_shortcuts(cx);
    });
    let (app, vcx) = cx.add_window_view(move |window, cx| {
        let mut settings = AppSettings::default();
        settings.updates.auto_check_on_startup = false;
        settings.allow_force_push = false;
        PathFinderApp::new(settings, settings_path, Some(work), window, cx)
    });
    vcx.run_until_parked();

    // 1. Symmetric diff fallback: staged -> unstaged -> untracked
    app.update(vcx, |a, cx| {
        a.select_file("staged_only.txt".into(), false, cx);
    });
    vcx.run_until_parked();
    app.read_with(vcx, |a, _| {
        let t = a.active_tab().unwrap();
        assert_eq!(t.diff_scope, DiffScope::IndexVsHead);
        assert!(!t.current_diffs.is_empty());
    });

    app.update(vcx, |a, cx| {
        a.select_file("src/main.rs".into(), false, cx);
    });
    vcx.run_until_parked();
    app.read_with(vcx, |a, _| {
        let t = a.active_tab().unwrap();
        assert_eq!(t.diff_scope, DiffScope::WorkingTreeVsIndex);
        assert!(!t.current_diffs.is_empty());
    });

    app.update(vcx, |a, cx| {
        a.select_file("brand_new.txt".into(), false, cx);
    });
    vcx.run_until_parked();
    app.read_with(vcx, |a, _| {
        let t = a.active_tab().unwrap();
        assert_eq!(t.diff_scope, DiffScope::WorkingTreeVsIndex);
        assert!(!t.current_diffs.is_empty());
    });

    // 2. Discarding a newly staged (`Added`) file removes it from index & disk
    app.update(vcx, |a, cx| {
        a.execute_discard(&["staged_only.txt".into()], false, cx);
    });
    vcx.run_until_parked();
    assert!(!repo.root().join("staged_only.txt").exists());
    app.update(vcx, |a, cx| {
        a.execute_discard(&["src/main.rs".into(), "brand_new.txt".into()], false, cx);
    });
    vcx.run_until_parked();

    // 3. New branch without upstream auto-publishes with `--set-upstream` via `push_default`
    repo.create_branch("feature/auto-pub", None, true).unwrap();
    fs::write(repo.root().join("pub.txt"), "hello\n").unwrap();
    repo.stage_files(&["pub.txt".to_string()]).unwrap();
    repo.commit(&CommitOptions {
        message: "publish branch".to_string(),
        ..Default::default()
    })
    .unwrap();
    app.update(
        vcx,
        pathfinder_app::state::PathFinderApp::refresh_active_repo,
    );
    vcx.run_until_parked();

    app.update(vcx, pathfinder_app::state::PathFinderApp::push_default);
    vcx.run_until_parked();

    let bare_check = SystemGitRunner::new(None, OutputLog::new())
        .run(&GitCommandSpec::new(
            &bare,
            ["rev-parse", "--verify", "refs/heads/feature/auto-pub"],
        ))
        .unwrap();
    assert!(bare_check.success);
    let st = repo.status(false).unwrap();
    assert_eq!(
        st.branch.upstream.as_deref(),
        Some("origin/feature/auto-pub")
    );

    // 4. PushTo & PushUpToCommit force options never silently push; they open ForcePushConfirm
    app.update(vcx, |a, cx| {
        a.push_to_async(
            "origin".into(),
            Some("feature/auto-pub".into()),
            true,
            true,
            false,
            cx,
        );
    });
    vcx.run_until_parked();
    app.read_with(vcx, |a, _| {
        assert!(matches!(a.modal, ActiveModal::ForcePushConfirm { .. }));
    });

    app.update(vcx, |a, cx| {
        a.modal = ActiveModal::None;
        a.push_up_to_commit_async(
            "origin".into(),
            "HEAD".into(),
            "feature/auto-pub".into(),
            true,
            cx,
        );
    });
    vcx.run_until_parked();
    app.read_with(vcx, |a, _| {
        assert!(matches!(a.modal, ActiveModal::ForcePushConfirm { .. }));
    });
}
