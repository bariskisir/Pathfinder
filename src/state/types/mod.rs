mod context_menu;
mod diff_hover;
mod modal;
mod repo_settings;
mod repo_settings_diff;
mod review_ui;
mod special_view;

pub use context_menu::{CloneStep, CloneWizardState, ContextMenuState, ContextMenuTarget};
pub use diff_hover::{GutterHoverActionKind, HoveredGutterBlock};
pub use modal::{ActiveModal, DeviceFlowModalState, PushTarget, TransferPlan, WorktreeAction};
pub use repo_settings::{RepoSettingsDraft, RepoSettingsTab};
pub use review_ui::{
    InlineCommentDraft, ReviewBoardState, ReviewBranchPickerKind, ReviewDetailTab, ReviewUiInputs,
};
pub use special_view::{ActiveSpecialView, BlameHighlightMode};

use crate::updates::ReleaseInfo;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TopMenu {
    Repository,
    Edit,
    View,
    Remote,
    Local,
    Branch,
    Query,
    Tools,
    Review,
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
        TopMenu::Query,
        TopMenu::Tools,
        TopMenu::Review,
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
            TopMenu::Query => "menu.query",
            TopMenu::Tools => "menu.tools",
            TopMenu::Review => "menu.review",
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
    Workspace,

    Git,

    StandardWindow,

    LogWorkingTree,

    LogOptions,

    BackgroundCommands,

    GitExecutable,

    GitConfig,

    Authentication,

    Appearance,

    Diff,

    Shortcuts,

    ExternalTools,

    DiffTools,

    ConflictSolvers,

    Telemetry,

    Updates,

    LowLevel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileSortColumn {
    Name,
    Directory,
    State,
}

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
    Commit,
    Output,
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
