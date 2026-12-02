use gpui_kit::{
    Bounds, Entity, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, Pixels, Point,
    ScrollDelta, ScrollEvent, ScrollSource, TestAppContext, TouchPhase, VisualTestContext, point,
    px,
};
use pathfinder_app::state::PathFinderApp;
use pathfinder_core::AppSettings;
use pathfinder_git::{CommitOptions, GitRepository, OutputLog, SystemGitRunner};
use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;

pub fn create_repo_with_files(file_names: &[&str]) -> (TempDir, GitRepository) {
    let dir = TempDir::new().unwrap();
    let runner = SystemGitRunner::new(None, OutputLog::new());
    let repo = GitRepository::init(dir.path(), Some("main"), runner).unwrap();
    repo.config_set_local("user.name", "Author HiddenInJournal")
        .unwrap();
    repo.config_set_local("user.email", "tester@pathfinder.dev")
        .unwrap();
    repo.config_set_local("commit.gpgsign", "false").unwrap();
    repo.config_set_local("core.autocrlf", "false").unwrap();

    for name in file_names {
        let p = dir.path().join(name);
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(&p, format!("initial {name}\n")).unwrap();
    }
    let owned: Vec<String> = file_names.iter().map(|s| (*s).to_string()).collect();
    repo.stage_files(&owned).unwrap();
    repo.commit(&CommitOptions {
        message: "initial commit".to_string(),
        ..Default::default()
    })
    .unwrap();

    fs::write(dir.path().join(file_names[0]), "second commit content\n").unwrap();
    repo.stage_files(&[file_names[0].to_string()]).unwrap();
    repo.commit(&CommitOptions {
        message: "second commit message".to_string(),
        ..Default::default()
    })
    .unwrap();

    for name in file_names {
        fs::write(dir.path().join(name), format!("modified {name}\n")).unwrap();
    }
    (dir, repo)
}

pub fn init_app(
    cx: &mut TestAppContext,
    repo_path: Option<PathBuf>,
) -> (TempDir, Entity<PathFinderApp>, VisualTestContext) {
    let settings_dir = TempDir::new().unwrap();
    let settings_path = settings_dir.path().join("settings.json");
    cx.update(|cx| {
        gpui_kit::init(cx);
        pathfinder_app::actions::bind_shortcuts(cx);
    });
    let (app_entity, vcx) = cx.add_window_view(|window, cx| {
        let mut settings = AppSettings::default();
        settings.updates.auto_check_on_startup = false;
        PathFinderApp::new(settings, settings_path.clone(), repo_path, window, cx)
    });
    vcx.run_until_parked();
    draw(vcx);
    (settings_dir, app_entity, vcx.clone())
}

pub fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
}

pub fn bounds_of(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    draw(cx);
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("expected debug_selector `{selector}` to be rendered"))
}

pub fn click_point(cx: &mut VisualTestContext, pos: Point<Pixels>, modifiers: Modifiers) {
    cx.simulate_mouse_move(pos, None, modifiers);
    cx.simulate_click(pos, modifiers);
    cx.run_until_parked();
    draw(cx);
}

pub fn click_selector(cx: &mut VisualTestContext, selector: &'static str, modifiers: Modifiers) {
    let b = bounds_of(cx, selector);
    click_point(cx, b.center(), modifiers);
}

pub fn double_click_selector(cx: &mut VisualTestContext, selector: &'static str) {
    let pos = bounds_of(cx, selector).center();
    cx.simulate_mouse_move(pos, None, Modifiers::default());
    cx.simulate_event(MouseDownEvent {
        position: pos,
        modifiers: Modifiers::default(),
        button: MouseButton::Left,
        click_count: 2,
        first_mouse: false,
    });
    cx.simulate_event(MouseUpEvent {
        position: pos,
        modifiers: Modifiers::default(),
        button: MouseButton::Left,
        click_count: 2,
    });
    cx.run_until_parked();
    draw(cx);
}

pub fn right_click_point(cx: &mut VisualTestContext, pos: Point<Pixels>) {
    cx.simulate_mouse_move(pos, None, Modifiers::default());
    cx.simulate_mouse_down(pos, MouseButton::Right, Modifiers::default());
    cx.simulate_mouse_up(pos, MouseButton::Right, Modifiers::default());
    cx.run_until_parked();
    draw(cx);
}

pub fn right_click_selector(cx: &mut VisualTestContext, selector: &'static str) {
    let pos = bounds_of(cx, selector).center();
    right_click_point(cx, pos);
}

pub fn scroll_at(cx: &mut VisualTestContext, pos: Point<Pixels>, dy_px: f32) {
    cx.simulate_mouse_move(pos, None, Modifiers::default());
    cx.simulate_event(ScrollEvent {
        position: pos,
        delta: ScrollDelta::Pixels(point(px(0.0), px(dy_px))),
        modifiers: Modifiers::default(),
        touch_phase: TouchPhase::Moved,
        source: ScrollSource::Pointer,
    });
    cx.run_until_parked();
    draw(cx);
}

#[cfg(target_os = "macos")]
pub const PRIMARY_A: &str = "cmd-a";
#[cfg(not(target_os = "macos"))]
pub const PRIMARY_A: &str = "ctrl-a";
