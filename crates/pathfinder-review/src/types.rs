//! Core provider-agnostic pull request and merge request review models.

use serde::{Deserialize, Serialize};

/// Supported code review hosting backends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum ReviewProviderKind {
    #[default]
    GitHub,
    GitLab,
}

impl ReviewProviderKind {
    /// Human-readable display name.
    pub fn label(self) -> &'static str {
        match self {
            Self::GitHub => "GitHub",
            Self::GitLab => "GitLab",
        }
    }

    /// Lowercase stable identifier for settings and credential accounts.
    pub fn slug(self) -> &'static str {
        match self {
            Self::GitHub => "github",
            Self::GitLab => "gitlab",
        }
    }

    /// Parses a persisted configuration slug into [`ReviewProviderKind`].
    pub fn from_slug(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "github" => Some(Self::GitHub),
            "gitlab" => Some(Self::GitLab),
            _ => None,
        }
    }
}

/// Lifecycle state filter for listing pull/merge requests.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum PullRequestState {
    #[default]
    Open,
    Closed,
    Merged,
}

impl PullRequestState {
    /// All state filter tabs in UI order.
    pub const ALL: [Self; 3] = [Self::Open, Self::Closed, Self::Merged];

    /// Canonical lowercase label.
    pub fn label(self) -> &'static str {
        match self {
            Self::Open => "Open",
            Self::Closed => "Closed",
            Self::Merged => "Merged",
        }
    }
}

/// Summary row for a single pull request or merge request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PullRequestSummary {
    pub number: u64,
    pub title: String,
    pub state: PullRequestState,
    pub author: String,
    pub source_branch: String,
    pub target_branch: String,
    pub web_url: String,
    pub updated_at: String,
    pub draft: bool,
    pub head_sha: String,
}

/// Single discussion or inline review comment on a PR/MR.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewComment {
    pub id: u64,
    pub author: String,
    pub body: String,
    pub created_at: String,
    pub path: Option<String>,
    pub line: Option<u32>,
}

/// CI check / status pipeline badge attached to the PR/MR head commit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewCheckRun {
    pub name: String,
    pub status: String,
    pub conclusion: Option<String>,
}

/// Detailed view payload for a selected PR/MR.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PullRequestDetail {
    pub summary: PullRequestSummary,
    pub body: String,
    pub mergeable: Option<bool>,
    pub comments: Vec<ReviewComment>,
    pub checks: Vec<ReviewCheckRun>,
}

/// Review verdict submitted by the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReviewDecision {
    Approve,
    RequestChanges,
    Comment,
}

/// Parameters for opening a new pull/merge request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreatePullRequestRequest {
    pub title: String,
    pub body: String,
    pub source_branch: String,
    pub target_branch: String,
    pub draft: bool,
}

/// Strategy used when merging an approved PR/MR.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum MergePullRequestMethod {
    #[default]
    Merge,
    Squash,
    Rebase,
}
