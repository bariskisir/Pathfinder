use gpui_kit::{
    Entity, MouseButton, MouseDownEvent, MouseUpEvent, ScrollDelta, ScrollEvent, TestAppContext,
    VisualTestContext, point, px,
};
use pathfinder_app::state::PathFinderApp;
use pathfinder_core::AppSettings;
use pathfinder_git::{
    CommitOptions, GitCommandSpec, GitRepository, OutputLog, PushOptions, SystemGitRunner,
};
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

pub fn init_app(
    cx: &mut TestAppContext,
    initial_repo: Option<PathBuf>,
    allow_force_push: bool,
) -> (
    TempDir,
    PathBuf,
    Entity<PathFinderApp>,
    &mut VisualTestContext,
) {
    let settings_dir = TempDir::new().unwrap();
    let settings_path = settings_dir.path().join("settings.json");

    cx.update(|cx| {
        gpui_kit::init(cx);
        pathfinder_app::actions::bind_shortcuts(cx);
    });
    let sp = settings_path.clone();
    let (app, vcx) = cx.add_window_view(move |window, cx| {
        let mut settings = AppSettings::default();
        settings.updates.auto_check_on_startup = false;
        settings.allow_force_push = allow_force_push;
        PathFinderApp::new(settings, sp, initial_repo, window, cx)
    });
    vcx.run_until_parked();
    draw(vcx);
    (settings_dir, settings_path, app, vcx)
}

pub fn draw(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
}

pub fn click_selector(cx: &mut VisualTestContext, selector: &'static str) {
    draw(cx);
    let bounds = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("expected debug_bounds for `{selector}`"));
    let pos = bounds.center();
    cx.simulate_event(MouseDownEvent {
        button: MouseButton::Left,
        position: pos,
        click_count: 1,
        ..Default::default()
    });
    cx.simulate_event(MouseUpEvent {
        button: MouseButton::Left,
        position: pos,
        click_count: 1,
        ..Default::default()
    });
    draw(cx);
}

pub fn scroll_selector_y(cx: &mut VisualTestContext, selector: &'static str, dy: f32) {
    draw(cx);
    let bounds = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("expected debug_bounds for `{selector}`"));
    cx.simulate_event(ScrollEvent {
        position: bounds.center(),
        delta: ScrollDelta::Pixels(point(px(0.0), px(dy))),
        ..Default::default()
    });
    draw(cx);
}

pub fn create_bare_and_amended_clone() -> (TempDir, PathBuf, PathBuf, String, String) {
    let dir = TempDir::new().unwrap();
    let runner = SystemGitRunner::new(None, OutputLog::new());
    let bare = dir.path().join("bare.git");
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

    fs::write(work.join("notes.txt"), "first\n").unwrap();
    repo.stage_all().unwrap();
    let orig_hash = repo
        .commit(&CommitOptions {
            message: "initial".into(),
            ..Default::default()
        })
        .unwrap();
    repo.push(&PushOptions {
        remote: Some("origin".into()),
        refspec: Some("main".into()),
        set_upstream: true,
        ..Default::default()
    })
    .unwrap();

    fs::write(work.join("notes.txt"), "amended\n").unwrap();
    repo.stage_all().unwrap();
    let amended_hash = repo
        .commit(&CommitOptions {
            message: "initial amended".into(),
            amend: true,
            ..Default::default()
        })
        .unwrap();
    (dir, bare, work, orig_hash, amended_hash)
}

pub fn bare_branch_hash(bare: &Path, branch: &str) -> String {
    SystemGitRunner::new(None, OutputLog::new())
        .run(&GitCommandSpec::new(
            bare,
            ["rev-parse", &format!("refs/heads/{branch}")],
        ))
        .unwrap()
        .stdout_lossy()
        .trim()
        .to_string()
}
