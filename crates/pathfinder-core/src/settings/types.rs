use crate::{DEFAULT_REPO_NAME, DEFAULT_REPO_OWNER};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Perspective {
    #[default]
    WorkingTree,
    #[serde(alias = "standard")]
    Workflow,
    LogGraph,
}

impl Perspective {
    pub fn label(self) -> &'static str {
        match self {
            Perspective::WorkingTree => "Working Tree",
            Perspective::Workflow => "Workflow",
            Perspective::LogGraph => "Log Graph",
        }
    }

    pub fn i18n_key(self) -> &'static str {
        match self {
            Perspective::WorkingTree => "perspective.working_tree",
            Perspective::Workflow => "perspective.workflow",
            Perspective::LogGraph => "perspective.log_graph",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum DiffViewMode {
    Unified,
    #[default]
    Split,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum DefaultPullMode {
    #[default]
    Merge,
    Rebase,
    FastForwardOnly,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct FileFilterSettings {
    pub show_unchanged: bool,
    pub show_ignored: bool,
    pub show_untracked: bool,
    pub recursive_subdirectories: bool,
    pub show_submodules: bool,
}

impl Default for FileFilterSettings {
    fn default() -> Self {
        Self {
            show_unchanged: false,
            show_ignored: false,
            show_untracked: true,
            recursive_subdirectories: true,
            show_submodules: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct UpdateSettings {
    pub auto_check_on_startup: bool,
    pub include_prereleases: bool,
    pub repo_owner: String,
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepoBookmark {
    pub name: String,
    pub path: PathBuf,
    #[serde(default)]
    pub group: Option<String>,
    #[serde(default)]
    pub favorite: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepoGroup {
    pub name: String,
    #[serde(default)]
    pub expanded: bool,
}
