mod context_menu;
mod diff_hover;
mod modal;
mod repo_settings;
mod repo_settings_diff;
mod special_view;

pub use context_menu::{CloneStep, CloneWizardState, ContextMenuState, ContextMenuTarget};
pub use diff_hover::{GutterHoverActionKind, HoveredGutterBlock};
pub use modal::ActiveModal;
pub use repo_settings::{RepoSettingsDraft, RepoSettingsTab};
pub use special_view::{ActiveSpecialView, BlameHighlightMode};

use pathfinder_updater::ReleaseInfo;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TopMenu {
    Repository,
    Edit,
    View,
    Remote,
    Local,
    Branch,
    Review,
    Query,
    Tools,
    Window,
    Help,
}

impl TopMenu {
    pub const ALL: [TopMenu; 11] = [
        TopMenu::Repository,
        TopMenu::Edit,
        TopMenu::View,
        TopMenu::Remote,
        TopMenu::Local,
        TopMenu::Branch,
        TopMenu::Review,
        TopMenu::Query,
        TopMenu::Tools,
        TopMenu::Window,
        TopMenu::Help,
    ];

    pub fn i18n_key(self) -> &'static str {
        match self {
            TopMenu::Repository => "menu.repository",
            TopMenu::Edit => "menu.edit",
            TopMenu::View => "menu.view",
            TopMenu::Local => "menu.local",
            TopMenu::Remote => "menu.remote",
            TopMenu::Branch => "menu.branch",
            TopMenu::Review => "menu.review",
            TopMenu::Query => "menu.query",
            TopMenu::Tools => "menu.tools",
            TopMenu::Window => "menu.window",
            TopMenu::Help => "menu.help",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RightLowerTab {
    Journal,
    Stashes,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FilesStatusFilter {
    #[default]
    All,
    Modified,
    Added,
    Deleted,
    Conflicted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkflowNavTab {
    Branches,
    Stashes,
    Reflog,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrefsTab {
    /// Main Window (perspective mode cards & startup options)
    Workspace,
    /// Commands (Commit, Push / Force Push, Pull & Fetch, Refresh, Checkout)
    Git,
    /// Commands -> Standard Window
    StandardWindow,
    /// Commands -> Log and Working Tree window
    LogWorkingTree,
    /// Commands -> Log and Working Tree window -> Log
    LogOptions,
    /// Commands -> Background Commands
    BackgroundCommands,
    /// Git Executable (path, Browse, version indicators)
    GitExecutable,
    /// Git Config (7-tab global config + config file paths)
    GitConfig,
    /// Authentication (SSH & Git credentials overview)
    Authentication,
    /// User Interface (Language, Theme, UI Scale, Date/Time, File Name Matches)
    Appearance,
    /// User Interface -> Built-in Text Editors (Font & Colors, Behavior, Languages)
    Diff,
    /// Keyboard Shortcuts (filterable table + custom bindings)
    Shortcuts,
    /// Tools (External tools)
    ExternalTools,
    /// Tools -> Diff Tools
    DiffTools,
    /// Tools -> Conflict Solvers
    ConflictSolvers,
    /// Proxy settings
    Proxy,
    /// Anonymous startup telemetry preference
    Telemetry,
    /// Pathfinder Updates
    Updates,
    /// Low-level Properties
    LowLevel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileSortColumn {
    Name,
    Directory,
    State,
}

/// Identifies a resizable column boundary in a data table for mouse-drag resizing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColumnResizeTarget {
    FilesName,
    FilesState,
    CommitFilesName,
    CommitFilesMod,
    PrefsLowLevelKey,
    PrefsShortcutCommand,
    PrefsShortcutBinding,
}

/// Active mouse-drag state while resizing a table column header border.
#[derive(Debug, Clone, Copy)]
pub struct ColumnResizeDrag {
    pub target: ColumnResizeTarget,
    pub start_x: f32,
    pub start_width: f32,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum LogRefScope {
    #[default]
    AllRefs,
    CurrentBranch,
    SelectedRef(String),
}

/// Active anchored split-button dropdown menu opened from the main desktop toolbar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolbarDropdown {
    Pull,
    Sync,
    Push,
    SaveStash,
    ApplyStash,
    Log,
    GitFlow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GitFlowActionKind {
    StartFeature,
    IntegrateDevelop,
    FinishFeature,
    StartHotfix,
    FinishHotfix,
    StartRelease,
    FinishRelease,
    StartSupport,
}

impl GitFlowActionKind {
    pub fn title(self) -> &'static str {
        match self {
            Self::StartFeature => "Git-Flow: Start Feature",
            Self::IntegrateDevelop => "Git-Flow: Integrate Develop",
            Self::FinishFeature => "Git-Flow: Finish Feature",
            Self::StartHotfix => "Git-Flow: Start Hotfix",
            Self::FinishHotfix => "Git-Flow: Finish Hotfix",
            Self::StartRelease => "Git-Flow: Start Release",
            Self::FinishRelease => "Git-Flow: Finish Release",
            Self::StartSupport => "Git-Flow: Start Support Branch",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FocusedPane {
    Repositories,
    Branches,
    #[default]
    Files,
    Changes,
    Journal,
    LogGraph,
    WorkflowGraph,
    CommitFiles,
    CommitDiff,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SplitFocusArea {
    #[default]
    List,
    Code,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Info,
    Success,
    Warning,
    Error,
}

#[derive(Debug, Clone)]
pub struct ToastMessage {
    pub kind: ToastKind,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateUiState {
    Idle,
    Checking,
    UpToDate { current: String, latest: String },
    Available(ReleaseInfo),
    Installing,
    InstalledPendingRestart { version: String },
    Error(String),
}
