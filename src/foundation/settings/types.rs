use crate::foundation::DEFAULT_REPO_NAME;
use crate::foundation::DEFAULT_REPO_OWNER;
use schemars::JsonSchema;
use serde::Deserialize;
use serde::Serialize;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(description = "Main window workspace perspective.")]
pub enum Perspective {
    #[default]
    #[schemars(
        description = "File-oriented Working Tree perspective (Repositories, Branches, Files, Changes, Journal)."
    )]
    WorkingTree,

    #[schemars(description = "Focused side-by-side review layout.")]
    Review,

    #[serde(alias = "standard")]
    #[schemars(description = "Workflow-oriented combined Working Tree + Commit Graph layout.")]
    Workflow,

    #[schemars(description = "Commit-oriented Log Graph perspective.")]
    LogGraph,
    Agents,
}

impl Perspective {
    pub fn label(self) -> &'static str {
        match self {
            Perspective::WorkingTree => "Working Tree",
            Perspective::Review => "Review",
            Perspective::Workflow => "Workflow",
            Perspective::LogGraph => "Log Graph",
            Perspective::Agents => "Agents",
        }
    }

    pub fn i18n_key(self) -> &'static str {
        match self {
            Perspective::WorkingTree => "perspective.working_tree",
            Perspective::Review => "perspective.review",
            Perspective::Workflow => "perspective.workflow",
            Perspective::LogGraph => "perspective.log_graph",
            Perspective::Agents => "perspective.agents",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(description = "Diff presentation style in the Changes pane and commit inspector.")]
pub enum DiffViewMode {
    #[schemars(description = "Single-column unified patch view.")]
    Unified,

    #[default]
    #[schemars(description = "Two-column side-by-side split view with Bezier hunk connectors.")]
    Split,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(description = "Execution order for the `Sync` toolbar/menu command.")]
pub enum SyncOrder {
    #[default]
    #[schemars(description = "Push local commits first, then pull upstream changes.")]
    PushThenPull,

    #[schemars(description = "Pull upstream changes first, then push local commits.")]
    PullThenPush,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(description = "Default strategy for `git pull`.")]
pub enum DefaultPullMode {
    #[default]
    #[schemars(description = "Merge fetched upstream changes into the current branch.")]
    Merge,

    #[schemars(description = "Rebase local commits onto the fetched upstream branch.")]
    Rebase,

    #[schemars(description = "Abort unless the branch can fast-forward cleanly.")]
    FastForwardOnly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(description = "Case sensitivity strategy for the File Filter input.")]
pub enum FilenameMatchMode {
    #[schemars(description = "Match exact character case (`Foo` matches `Foo`, not `foo`).")]
    Exact,

    #[default]
    #[schemars(description = "Case-insensitive substring matching (`Foo` matches `Foo` and `foo`).")]
    IgnoreCase,

    #[schemars(description = "Case-insensitive unless the filter contains uppercase characters.")]
    SmartUpperCase,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(description = "Handling of comment lines (prefixed with `core.commentChar`) in commit messages.")]
pub enum CommitCommentMode {
    #[schemars(description = "Preserve commit message verbatim without stripping comments.")]
    KeepAsIs,

    #[default]
    #[schemars(description = "Prompt when potential comment lines are detected.")]
    Ask,

    #[schemars(description = "Automatically strip lines starting with `#` / `core.commentChar`.")]
    Strip,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
#[schemars(description = "Pattern-to-tool rule used by Diff Tools and Conflict Solvers preferences.")]
pub struct DiffToolRule {
    #[schemars(description = "Glob pattern matched against repository-relative file paths (e.g. `*`, `*.png`).")]
    pub pattern: String,

    #[schemars(description = "Executable command path or display name when `builtin` is true.")]
    pub command: String,

    #[schemars(description = "Command-line argument template (`${leftFile}`, `${rightFile}`, `${mergedFile}`).")]
    pub arguments: String,

    #[schemars(description = "Whether this rule invokes Pathfinder's built-in viewer/solver.")]
    pub builtin: bool,
}

impl Default for DiffToolRule {
    fn default() -> Self {
        Self { pattern: "*".to_string(), command: "Built-in".to_string(), arguments: String::new(), builtin: true }
    }
}

impl DiffToolRule {
    pub fn default_diff_tools() -> Vec<Self> {
        vec![Self {
            pattern: "*".to_string(),
            command: "Built-in file compare".to_string(),
            arguments: String::new(),
            builtin: true,
        }]
    }

    pub fn default_conflict_solvers() -> Vec<Self> {
        vec![Self {
            pattern: "*".to_string(),
            command: "Built-in Conflict Solver".to_string(),
            arguments: String::new(),
            builtin: true,
        }]
    }
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct EditorBehaviorSettings {
    #[schemars(description = "Highlight the active cursor line in text panes.")]
    pub highlight_current_line: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
#[schemars(description = "File state visibility toggles in the Working Tree Files pane and View menu.")]
pub struct FileFilterSettings {
    #[schemars(description = "Include unmodified tracked files in the Working Tree list.")]
    pub show_unchanged: bool,

    #[schemars(description = "Include `.gitignore`d files in the Working Tree list.")]
    pub show_ignored: bool,

    #[schemars(description = "Include untracked/unversioned files in the Working Tree list.")]
    pub show_untracked: bool,

    #[schemars(description = "Include files inside subdirectories of the selected folder.")]
    pub recursive_subdirectories: bool,

    #[schemars(description = "Show files belonging to nested submodules.")]
    pub show_submodules: bool,

    #[schemars(description = "Include files marked `--assume-unchanged`.")]
    pub show_assume_unchanged: bool,

    #[schemars(description = "Include files marked `--skip-worktree`.")]
    pub show_skipped: bool,

    #[schemars(description = "Show original source paths alongside renamed files.")]
    pub show_rename_sources: bool,

    #[schemars(description = "Split Working Tree and Index status columns when viewing files.")]
    pub separate_working_tree_and_index: bool,
}

impl Default for FileFilterSettings {
    fn default() -> Self {
        Self {
            show_unchanged: false,
            show_ignored: false,
            show_untracked: true,
            recursive_subdirectories: true,
            show_submodules: true,
            show_assume_unchanged: false,
            show_skipped: false,
            show_rename_sources: false,
            separate_working_tree_and_index: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
#[schemars(
    description = "Non-secret pull request review host configuration; access tokens live in OS credential storage."
)]
pub struct ReviewProviderConfig {
    #[schemars(description = "Provider slug (`github`).")]
    pub provider: String,

    #[schemars(description = "Hostname (for example `github.com` or an Enterprise host).")]
    pub host: String,

    #[schemars(description = "Optional custom REST API base URL override.")]
    pub api_base_url: Option<String>,

    #[schemars(description = "Optional preferred Git remote name for this host.")]
    pub remote_name: Option<String>,
}

impl Default for ReviewProviderConfig {
    fn default() -> Self {
        Self {
            provider: "github".to_string(),
            host: "github.com".to_string(),
            api_base_url: None,
            remote_name: None,
        }
    }
}

#[path = "repository.rs"]
mod repository;
pub use repository::ChangesScope;
pub use repository::JournalViewSettings;
pub use repository::RepoBookmark;
pub use repository::RepoGroup;
pub use repository::UpdateSettings;
pub use repository::WorkingTreeJournalPosition;
#[path = "toolbar.rs"]
mod toolbar;
pub use toolbar::ToolbarButtonsVisibility;
pub use toolbar::ToolbarGroupsVisibility;
