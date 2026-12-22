//! Typed configuration enums and sub-structs persisted in `AppSettings`.

use crate::DEFAULT_REPO_NAME;
use crate::DEFAULT_REPO_OWNER;
use schemars::JsonSchema;
use serde::Deserialize;
use serde::Serialize;
use std::path::PathBuf;

/// Main window workspace perspective.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Perspective {
    /// File-oriented Working Tree perspective (Repositories, Branches, Files, Changes, Journal).
    #[default]
    WorkingTree,
    /// Focused side-by-side review layout.
    Review,
    /// Workflow-oriented combined Working Tree + Commit Graph layout.
    #[serde(alias = "standard")]
    Workflow,
    /// Commit-oriented Log Graph perspective.
    LogGraph,
}

impl Perspective {
    /// Human-readable English label for diagnostics and fallback display.
    pub fn label(self) -> &'static str {
        match self {
            Perspective::WorkingTree => "Working Tree",
            Perspective::Review => "Review",
            Perspective::Workflow => "Workflow",
            Perspective::LogGraph => "Log Graph",
        }
    }

    /// Localization key in `locales/*.json`.
    pub fn i18n_key(self) -> &'static str {
        match self {
            Perspective::WorkingTree => "perspective.working_tree",
            Perspective::Review => "perspective.review",
            Perspective::Workflow => "perspective.workflow",
            Perspective::LogGraph => "perspective.log_graph",
        }
    }
}

/// Diff presentation style in the Changes pane and commit inspector.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum DiffViewMode {
    /// Single-column unified patch view.
    Unified,
    /// Two-column side-by-side split view with Bezier hunk connectors.
    #[default]
    Split,
}

/// Execution order for the `Sync` toolbar/menu command.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SyncOrder {
    /// Push local commits first, then pull upstream changes.
    #[default]
    PushThenPull,
    /// Pull upstream changes first, then push local commits.
    PullThenPush,
}

/// Default strategy for `git pull`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum DefaultPullMode {
    /// Merge fetched upstream changes into the current branch.
    #[default]
    Merge,
    /// Rebase local commits onto the fetched upstream branch.
    Rebase,
    /// Abort unless the branch can fast-forward cleanly.
    FastForwardOnly,
}

/// Case sensitivity strategy for the File Filter input.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum FilenameMatchMode {
    /// Match exact character case (`Foo` matches `Foo`, not `foo`).
    Exact,
    /// Case-insensitive substring matching (`Foo` matches `Foo` and `foo`).
    #[default]
    IgnoreCase,
    /// Case-insensitive unless the filter contains uppercase characters.
    SmartUpperCase,
}

/// Handling of comment lines (prefixed with `core.commentChar`) in commit messages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CommitCommentMode {
    /// Preserve commit message verbatim without stripping comments.
    KeepAsIs,
    /// Prompt when potential comment lines are detected.
    #[default]
    Ask,
    /// Automatically strip lines starting with `#` / `core.commentChar`.
    Strip,
}

/// Network proxy selection for Git HTTP(S) and update checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ProxyMode {
    /// Connect directly without any proxy.
    None,
    /// Respect OS / environment proxy configuration.
    #[default]
    System,
    /// Route requests through an explicit manual proxy host and port.
    Manual,
}

/// Network proxy settings persisted in `AppSettings`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default, JsonSchema)]
#[serde(default)]
pub struct ProxySettings {
    /// Active proxy resolution mode.
    pub mode: ProxyMode,
    /// Manual proxy host (used only when `mode == ProxyMode::Manual`).
    pub host: String,
    /// Manual proxy port (used only when `mode == ProxyMode::Manual`).
    pub port: u16,
    /// Optional proxy username (passwords are never stored in settings JSON).
    pub username: String,
}

/// Pattern-to-tool rule used by Diff Tools and Conflict Solvers preferences.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct DiffToolRule {
    /// Glob pattern matched against repository-relative file paths (e.g. `*`, `*.png`).
    pub pattern: String,
    /// Executable command path or display name when `builtin` is true.
    pub command: String,
    /// Command-line argument template (`${leftFile}`, `${rightFile}`, `${mergedFile}`).
    pub arguments: String,
    /// Whether this rule invokes Pathfinder's built-in viewer/solver.
    pub builtin: bool,
}

impl Default for DiffToolRule {
    fn default() -> Self {
        Self {
            pattern: "*".to_string(),
            command: "Built-in".to_string(),
            arguments: String::new(),
            builtin: true,
        }
    }
}

impl DiffToolRule {
    /// Default built-in diff tool fallback rule.
    pub fn default_diff_tools() -> Vec<Self> {
        vec![Self {
            pattern: "*".to_string(),
            command: "Built-in file compare".to_string(),
            arguments: String::new(),
            builtin: true,
        }]
    }

    /// Default built-in 3-way conflict solver fallback rule.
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

fn default_font_family() -> String {
    "Consolas".to_string()
}

/// Built-in diff and inline compare editor preferences.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct EditorBehaviorSettings {
    /// Monospace font family used in diff, compare, and blame panes.
    #[serde(default = "default_font_family")]
    pub font_family: String,
    /// Highlight the active cursor line in text panes.
    pub highlight_current_line: bool,
}

impl Default for EditorBehaviorSettings {
    fn default() -> Self {
        Self {
            font_family: default_font_family(),
            highlight_current_line: false,
        }
    }
}

/// File state visibility toggles in the Working Tree Files pane and View menu.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct FileFilterSettings {
    /// Include unmodified tracked files in the Working Tree list.
    pub show_unchanged: bool,
    /// Include `.gitignore`d files in the Working Tree list.
    pub show_ignored: bool,
    /// Include untracked/unversioned files in the Working Tree list.
    pub show_untracked: bool,
    /// Include files inside subdirectories of the selected folder.
    pub recursive_subdirectories: bool,
    /// Show files belonging to nested submodules.
    pub show_submodules: bool,
    /// Include files marked `--assume-unchanged`.
    pub show_assume_unchanged: bool,
    /// Include files marked `--skip-worktree`.
    pub show_skipped: bool,
    /// Show original source paths alongside renamed files.
    pub show_rename_sources: bool,
    /// Split Working Tree and Index status columns when viewing files.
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

/// Toolbar section visibility switches configurable via `Configure Toolbar...`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct ToolbarGroupsVisibility {
    /// Show Pull / Fetch / Sync / Push buttons.
    #[serde(default = "default_true")]
    pub sync: bool,
    /// Show Commit / Stage / Index Editor / Unstage / Discard buttons.
    #[serde(default = "default_true")]
    pub commit: bool,
    /// Show Save Stash / Apply Stash buttons.
    #[serde(default = "default_true")]
    pub stash: bool,
    /// Show Log / Blame / Investigate / Conflicts buttons.
    #[serde(default = "default_true")]
    pub inspect: bool,
    /// Show Git-Flow / Branch / Merge / Rebase / Refresh buttons.
    #[serde(default = "default_true")]
    pub branch: bool,
    /// Show right-side perspective switcher buttons (Working Tree / Review / Workflow / Log Graph).
    #[serde(default = "default_true")]
    pub perspectives: bool,
}

impl Default for ToolbarGroupsVisibility {
    fn default() -> Self {
        Self {
            sync: true,
            commit: true,
            stash: true,
            inspect: true,
            branch: true,
            perspectives: true,
        }
    }
}

/// Per-button toolbar visibility switches configurable via `Configure Toolbar...`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct ToolbarButtonsVisibility {
    /// Show Pull button in the Sync group (Fetch actions live in Pull's dropdown menu).
    #[serde(default = "default_true")]
    pub pull: bool,
    /// Legacy setting retained for config compatibility; Fetch lives inside the `Pull` dropdown.
    #[serde(default)]
    pub fetch: bool,
    /// Show Sync button in the Sync group.
    #[serde(default = "default_true")]
    pub sync: bool,
    /// Show Push button in the Sync group.
    #[serde(default = "default_true")]
    pub push: bool,
    /// Show Commit button in the Commit group.
    #[serde(default = "default_true")]
    pub commit: bool,
    /// Show Stage button in the Commit group.
    #[serde(default = "default_true")]
    pub stage: bool,
    /// Show Index Editor button in the Commit group.
    #[serde(default = "default_true")]
    pub index_editor: bool,
    /// Show Unstage button in the Commit group.
    #[serde(default = "default_true")]
    pub unstage: bool,
    /// Show Discard button in the Commit group.
    #[serde(default = "default_true")]
    pub discard: bool,
    /// Show Save Stash button in the Stash group.
    #[serde(default = "default_true")]
    pub save_stash: bool,
    /// Show Apply Stash button in the Stash group.
    #[serde(default = "default_true")]
    pub apply_stash: bool,
    /// Show Log button in the Inspect group (opt-in; off by default).
    #[serde(default)]
    pub log: bool,
    /// Show Blame button in the Inspect group (on by default).
    #[serde(default = "default_true")]
    pub blame: bool,
    /// Show Search / Grep button in the Inspect group (opt-in; off by default).
    #[serde(default)]
    pub investigate: bool,
    /// Show Conflicts button in the Inspect group (opt-in; off by default).
    #[serde(default)]
    pub conflicts: bool,
    /// Show Git-Flow button in the Branch group.
    #[serde(default = "default_true")]
    pub git_flow: bool,
    /// Show Branch button in the Branch group.
    #[serde(default = "default_true")]
    pub branch: bool,
    /// Show Merge button in the Branch group.
    #[serde(default = "default_true")]
    pub merge: bool,
    /// Show Rebase button in the Branch group.
    #[serde(default = "default_true")]
    pub rebase: bool,
    /// Show Refresh button in the Branch group.
    #[serde(default = "default_true")]
    pub refresh: bool,
    /// Show Working Tree button in the Perspectives group.
    #[serde(default = "default_true")]
    pub working_tree: bool,
    /// Show Review button in the Perspectives group.
    #[serde(default = "default_true")]
    pub review: bool,
    /// Show Workflow button in the Perspectives group.
    #[serde(default = "default_true")]
    pub workflow: bool,
    /// Show Log Graph button in the Perspectives group.
    #[serde(default = "default_true")]
    pub log_graph: bool,
}

impl Default for ToolbarButtonsVisibility {
    fn default() -> Self {
        Self {
            pull: true,
            fetch: false,
            sync: true,
            push: true,
            commit: true,
            stage: true,
            index_editor: true,
            unstage: true,
            discard: true,
            save_stash: true,
            apply_stash: true,
            log: false,
            blame: true,
            investigate: false,
            conflicts: false,
            git_flow: true,
            branch: true,
            merge: true,
            rebase: true,
            refresh: true,
            working_tree: true,
            review: true,
            workflow: true,
            log_graph: true,
        }
    }
}

impl ToolbarButtonsVisibility {
    /// Returns the compact 10-action preset (plus right-side perspective switchers).
    pub fn compact_preset() -> Self {
        Self {
            pull: true,
            fetch: false,
            sync: true,
            push: true,
            commit: false,
            stage: true,
            index_editor: false,
            unstage: true,
            discard: true,
            save_stash: true,
            apply_stash: false,
            log: true,
            blame: false,
            investigate: false,
            conflicts: false,
            git_flow: false,
            branch: false,
            merge: true,
            rebase: true,
            refresh: false,
            working_tree: true,
            review: true,
            workflow: true,
            log_graph: true,
        }
    }
}

/// Docked placement for the Journal & Stashes pane in Working Tree perspective.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum WorkingTreeJournalPosition {
    /// Docked on the right side of Files/Changes (default split workspace).
    #[default]
    Right,
    /// Docked full-width below the Changes pane.
    Bottom,
}

/// Change visibility scope in the Working Tree Files pane.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ChangesScope {
    /// Show both staged and unstaged changes together.
    #[default]
    AllChanges,
    /// Restrict to unstaged working tree modifications.
    WorkingTreeOnly,
    /// Restrict to changes currently staged in the index.
    StagedOnly,
}

/// Per-pane display toggles for the Working Tree Journal commit list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct JournalViewSettings {
    /// Show the relative/formatted commit timestamp column.
    #[serde(default = "default_true")]
    pub show_commit_date: bool,
    /// Show author initial badge inline on commit rows.
    #[serde(default)]
    pub show_commit_author: bool,
    /// Show abbreviated commit SHA alongside the subject.
    #[serde(default)]
    pub show_commit_hash: bool,
    /// Show compact single-line branch/tag pills inline on Journal rows.
    #[serde(default = "default_true")]
    pub compact_ref_badges: bool,
    /// Show the mini commit-graph dot and lane connector column.
    #[serde(default = "default_true")]
    pub show_graph_column: bool,
}

impl Default for JournalViewSettings {
    fn default() -> Self {
        Self {
            show_commit_date: true,
            show_commit_author: false,
            show_commit_hash: false,
            compact_ref_badges: true,
            show_graph_column: true,
        }
    }
}

/// Auto-update check preferences for GitHub Releases.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct UpdateSettings {
    /// Check for new Pathfinder releases automatically on startup.
    pub auto_check_on_startup: bool,
    /// Include pre-release builds when checking for updates.
    pub include_prereleases: bool,
    /// GitHub repository owner serving release assets.
    pub repo_owner: String,
    /// GitHub repository name serving release assets.
    pub repo_name: String,
}

impl Default for UpdateSettings {
    fn default() -> Self {
        Self {
            auto_check_on_startup: true,
            include_prereleases: false,
            repo_owner: DEFAULT_REPO_OWNER.to_string(),
            repo_name: DEFAULT_REPO_NAME.to_string(),
        }
    }
}

/// Persisted repository bookmark shown in the Repositories sidebar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct RepoBookmark {
    /// Display name of the repository.
    pub name: String,
    /// Filesystem root directory of the repository.
    #[schemars(with = "String")]
    pub path: PathBuf,
    /// Optional logical group name.
    #[serde(default)]
    pub group: Option<String>,
    /// Whether this repository is pinned as a favorite.
    #[serde(default)]
    pub favorite: bool,
}

/// Collapsible group of repository bookmarks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct RepoGroup {
    /// Display name of the repository group.
    pub name: String,
    /// Whether the group is currently expanded in the sidebar.
    #[serde(default)]
    pub expanded: bool,
}

/// Non-secret remote code-review provider configuration (`provider` + host + optional custom API base).
/// Access tokens are never serialized to `settings.json`; they live in the OS keychain.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ReviewProviderConfig {
    /// Provider slug (`"github"` or `"gitlab"`).
    pub provider: String,
    /// Hostname (e.g. `"github.com"`, `"gitlab.com"`, or self-hosted domain).
    pub host: String,
    /// Optional custom REST API base URL for self-hosted instances.
    #[serde(default)]
    pub api_base_url: Option<String>,
    /// Optional matching remote name (e.g. `"origin"`).
    #[serde(default)]
    pub remote_name: Option<String>,
}
