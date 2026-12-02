#[allow(unused_imports)]
pub mod prelude {
    pub use super::{create_temp_git_repo, simulate_double_click};
    pub use gpui_kit::{
        Entity, MouseButton, MouseDownEvent, MouseUpEvent, ScrollStrategy, TestAppContext,
        VisualTestContext, point, px,
    };
    pub use pathfinder_app::actions::*;
    pub use pathfinder_app::state::{
        ActiveModal, ActiveSpecialView, CloneStep, CloneWizardState, ContextMenuTarget,
        FileSortColumn, FocusedPane, GitFlowActionKind, LOG_PAGE_SIZE, LogRefScope, PathFinderApp,
        PrefsTab, RightLowerTab, ToastKind, TopMenu, WorkflowNavTab,
    };
    pub use pathfinder_core::{
        APP_NAME, APP_VERSION, AppSettings, Catalog, DefaultPullMode, DiffViewMode, LayoutRatios,
        PaneVisibility, Perspective, ResolvedThemeMode, ThemePreference, WindowBoundsState,
    };
    pub use pathfinder_git::{
        BranchInfo, CommitEntry, CommitOptions, ConflictBlock, ConflictResolution, DiffScope,
        FileChangeKind, FileStatusEntry, GitCommandSpec, GitFlowConfig, GitRepository, LogQuery,
        MergeMode, OutputLog, PullMode, PushOptions, RebaseAction, ResetMode, StashSaveOptions,
        SystemGitRunner, TagInfo, compute_commit_graph,
    };
    pub use std::fs;
    pub use std::rc::Rc;
    pub use std::time::Instant;
    pub use tempfile::TempDir;
}

use gpui_kit::{MouseButton, MouseDownEvent, MouseUpEvent};
use pathfinder_git::{CommitOptions, GitRepository, OutputLog, SystemGitRunner};
use std::fs;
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

pub fn simulate_double_click(
    cx: &mut gpui_kit::VisualTestContext,
    pos: gpui_kit::Point<gpui_kit::Pixels>,
) {
    cx.simulate_mouse_move(pos, None, Default::default());
    cx.simulate_event(MouseDownEvent {
        button: MouseButton::Left,
        position: pos,
        modifiers: Default::default(),
        click_count: 2,
        first_mouse: false,
    });
    cx.simulate_event(MouseUpEvent {
        button: MouseButton::Left,
        position: pos,
        modifiers: Default::default(),
        click_count: 2,
    });
}
