use gpui_kit::{
    Entity, MouseButton, MouseDownEvent, MouseUpEvent, TestAppContext, VisualTestContext,
};
use pathfinder_app::state::PathFinderApp;
use pathfinder_core::AppSettings;
use pathfinder_git::{CommitOptions, GitRepository, OutputLog, SystemGitRunner};
use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;

pub fn create_temp_git_repo() -> (TempDir, GitRepository) {
    let dir = TempDir::new().unwrap();
    let runner = SystemGitRunner::new(None, OutputLog::new());
    let repo = GitRepository::init(dir.path(), Some("main"), runner).unwrap();
    repo.config_set_local("user.name", "UI Tester").unwrap();
    repo.config_set_local("user.email", "ui@pathfinder.dev")
        .unwrap();
    repo.config_set_local("commit.gpgsign", "false").unwrap();
    repo.config_set_local("core.autocrlf", "false").unwrap();

    fs::create_dir_all(dir.path().join("src")).unwrap();
    fs::write(dir.path().join("src/main.rs"), "fn main() {}\n").unwrap();
    repo.stage_files(&["src/main.rs".to_string()]).unwrap();
    repo.commit(&CommitOptions {
        message: "initial commit".to_string(),
        ..Default::default()
    })
    .unwrap();
    (dir, repo)
}

pub fn launch_app(
    cx: &mut TestAppContext,
    repo_path: PathBuf,
) -> (TempDir, Entity<PathFinderApp>, &mut VisualTestContext) {
    let settings_dir = TempDir::new().unwrap();
    let settings_path = settings_dir.path().join("settings.json");
    cx.update(|cx| {
        gpui_kit::init(cx);
        pathfinder_app::actions::bind_shortcuts(cx);
    });
    let (app_entity, vcx) = cx.add_window_view(|window, cx| {
        let mut settings = AppSettings::default();
        settings.updates.auto_check_on_startup = false;
        PathFinderApp::new(settings, settings_path.clone(), Some(repo_path), window, cx)
    });
    draw_frame(vcx);
    (settings_dir, app_entity, vcx)
}

pub fn draw_frame(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
}

pub fn click_selector(cx: &mut VisualTestContext, selector: &'static str) {
    let bounds = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("expected debug_bounds for `{selector}`"));
    let pt = bounds.center();
    cx.simulate_mouse_move(pt, None, Default::default());
    cx.simulate_click(pt, Default::default());
    draw_frame(cx);
}

pub fn double_click_selector(cx: &mut VisualTestContext, selector: &'static str) {
    let bounds = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("expected debug_bounds for `{selector}`"));
    let pt = bounds.center();
    cx.simulate_mouse_move(pt, None, Default::default());
    for count in [1usize, 2usize] {
        cx.simulate_event(MouseDownEvent {
            position: pt,
            modifiers: Default::default(),
            button: MouseButton::Left,
            click_count: count,
            first_mouse: false,
        });
        cx.simulate_event(MouseUpEvent {
            position: pt,
            modifiers: Default::default(),
            button: MouseButton::Left,
            click_count: count,
        });
    }
    draw_frame(cx);
}

pub fn right_click_selector(cx: &mut VisualTestContext, selector: &'static str) {
    let bounds = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("expected debug_bounds for `{selector}`"));
    let pt = bounds.center();
    cx.simulate_mouse_move(pt, None, Default::default());
    cx.simulate_event(MouseDownEvent {
        position: pt,
        modifiers: Default::default(),
        button: MouseButton::Right,
        click_count: 1,
        first_mouse: false,
    });
    draw_frame(cx);
}
