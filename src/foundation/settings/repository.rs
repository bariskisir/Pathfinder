use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(description = "Docked placement for the Journal & Stashes pane in Working Tree perspective.")]
pub enum WorkingTreeJournalPosition {
    #[default]
    #[schemars(description = "Docked on the right side of Files/Changes (default split workspace).")]
    Right,

    #[schemars(description = "Docked full-width below the Changes pane.")]
    Bottom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(description = "Change visibility scope in the Working Tree Files pane.")]
pub enum ChangesScope {
    #[default]
    #[schemars(description = "Show both staged and unstaged changes together.")]
    AllChanges,

    #[schemars(description = "Restrict to unstaged working tree modifications.")]
    WorkingTreeOnly,

    #[schemars(description = "Restrict to changes currently staged in the index.")]
    StagedOnly,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
#[schemars(description = "Per-pane display toggles for the Working Tree Journal commit list.")]
pub struct JournalViewSettings {
    #[serde(default = "default_true")]
    #[schemars(description = "Show the relative/formatted commit timestamp column.")]
    pub show_commit_date: bool,

    #[serde(default)]
    #[schemars(description = "Show author initial badge inline on commit rows.")]
    pub show_commit_author: bool,

    #[serde(default)]
    #[schemars(description = "Show abbreviated commit SHA alongside the subject.")]
    pub show_commit_hash: bool,

    #[serde(default = "default_true")]
    #[schemars(description = "Show compact single-line branch/tag pills inline on Journal rows.")]
    pub compact_ref_badges: bool,

    #[serde(default = "default_true")]
    #[schemars(description = "Show the mini commit-graph dot and lane connector column.")]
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
#[schemars(description = "Auto-update check preferences for GitHub Releases.")]
pub struct UpdateSettings {
    #[schemars(description = "Check for new Pathfinder releases automatically on startup.")]
    pub auto_check_on_startup: bool,

    #[schemars(description = "Include pre-release builds when checking for updates.")]
    pub include_prereleases: bool,

    #[schemars(description = "GitHub repository owner serving release assets.")]
    pub repo_owner: String,

    #[schemars(description = "GitHub repository name serving release assets.")]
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(description = "Persisted repository bookmark shown in the Repositories sidebar.")]
pub struct RepoBookmark {
    #[schemars(description = "Display name of the repository.")]
    pub name: String,

    #[schemars(with = "String")]
    #[schemars(description = "Filesystem root directory of the repository.")]
    pub path: PathBuf,

    #[serde(default)]
    #[schemars(description = "Optional logical group name.")]
    pub group: Option<String>,

    #[serde(default)]
    #[schemars(description = "Whether this repository is pinned as a favorite.")]
    pub favorite: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(description = "Collapsible group of repository bookmarks.")]
pub struct RepoGroup {
    #[schemars(description = "Display name of the repository group.")]
    pub name: String,

    #[serde(default)]
    #[schemars(description = "Whether the group is currently expanded in the sidebar.")]
    pub expanded: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(
    description = "Non-secret remote code-review provider configuration (`provider` + host + optional custom API base).\nAccess tokens are never serialized to `settings.json`; they live in the OS keychain."
)]
pub struct ReviewProviderConfig {
    #[schemars(description = "Provider slug (`\"github\"` or `\"gitlab\"`).")]
    pub provider: String,

    #[schemars(description = "Hostname (e.g. `\"github.com\"`, `\"gitlab.com\"`, or self-hosted domain).")]
    pub host: String,

    #[serde(default)]
    #[schemars(description = "Optional custom REST API base URL for self-hosted instances.")]
    pub api_base_url: Option<String>,

    #[serde(default)]
    #[schemars(description = "Optional matching remote name (e.g. `\"origin\"`).")]
    pub remote_name: Option<String>,
}
