use serde::{Deserialize, Serialize};

pub const PR_PAGE_SIZE: u32 = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum ReviewProviderKind {
    #[default]
    GitHub,
    Bitbucket,
    GitLab,
}

impl ReviewProviderKind {
    pub const ALL: [Self; 3] = [Self::GitHub, Self::Bitbucket, Self::GitLab];

    pub fn label(self) -> &'static str {
        match self {
            Self::GitHub => "GitHub",
            Self::Bitbucket => "Bitbucket",
            Self::GitLab => "GitLab",
        }
    }

    pub fn slug(self) -> &'static str {
        match self {
            Self::GitHub => "github",
            Self::Bitbucket => "bitbucket",
            Self::GitLab => "gitlab",
        }
    }

    pub fn is_implemented(self) -> bool {
        matches!(self, Self::GitHub)
    }

    pub fn from_slug(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "github" => Some(Self::GitHub),
            "bitbucket" => Some(Self::Bitbucket),
            "gitlab" => Some(Self::GitLab),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum PullRequestState {
    #[default]
    Open,
    Closed,
    Merged,
    All,
}

impl PullRequestState {
    pub const ALL: [Self; 4] = [Self::Open, Self::Closed, Self::Merged, Self::All];

    pub fn label(self) -> &'static str {
        match self {
            Self::Open => "Open",
            Self::Closed => "Closed",
            Self::Merged => "Merged",
            Self::All => "All",
        }
    }

    pub fn i18n_key(self) -> &'static str {
        match self {
            Self::Open => "review.state_open",
            Self::Closed => "review.state_closed",
            Self::Merged => "review.state_merged",
            Self::All => "review.state_all",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PullRequestLabel {
    pub name: String,
    pub color: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PullRequestSummary {
    pub number: u64,
    pub title: String,
    pub state: PullRequestState,
    pub author: String,
    pub source_branch: String,
    pub source_owner: String,
    pub head_repo_clone_url: Option<String>,
    pub is_fork: bool,
    pub target_branch: String,
    pub web_url: String,
    pub created_at: String,
    pub updated_at: String,
    pub draft: bool,
    pub head_sha: String,
    pub labels: Vec<PullRequestLabel>,
    pub requested_reviewers: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewComment {
    pub id: u64,
    pub author: String,
    pub body: String,
    pub created_at: String,
    pub path: Option<String>,
    pub line: Option<u32>,
    pub side: Option<String>,
    pub diff_hunk: Option<String>,
    pub in_reply_to_id: Option<u64>,
    pub html_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewEntry {
    pub id: u64,
    pub author: String,
    pub state: String,
    pub body: String,
    pub submitted_at: String,
    pub html_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PullRequestFile {
    pub filename: String,
    pub previous_filename: Option<String>,
    pub status: String,
    pub additions: u32,
    pub deletions: u32,
    pub changes: u32,
    pub patch: Option<String>,
    pub blob_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PullRequestCommit {
    pub sha: String,
    pub short_sha: String,
    pub subject: String,
    pub author: String,
    pub date: String,
    pub html_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewCheckRun {
    pub name: String,
    pub status: String,
    pub conclusion: Option<String>,
    pub html_url: Option<String>,
    pub app_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PullRequestDetail {
    pub summary: PullRequestSummary,
    pub body: String,
    pub mergeable: Option<bool>,
    pub mergeable_state: Option<String>,
    pub additions: u32,
    pub deletions: u32,
    pub changed_files: u32,
    pub commits_count: u32,
    pub merged_by: Option<String>,
    pub merged_at: Option<String>,
    pub comments: Vec<ReviewComment>,
    pub review_comments: Vec<ReviewComment>,
    pub reviews: Vec<ReviewEntry>,
    pub files: Vec<PullRequestFile>,
    pub commits: Vec<PullRequestCommit>,
    pub checks: Vec<ReviewCheckRun>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReviewDecision {
    Approve,
    RequestChanges,
    Comment,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum MergePullRequestMethod {
    #[default]
    Merge,
    Squash,
    Rebase,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MergePullRequestRequest {
    pub method: MergePullRequestMethod,
    pub commit_title: Option<String>,
    pub commit_message: Option<String>,
    pub head_sha: Option<String>,
    pub delete_remote_branch: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreatePullRequestRequest {
    pub title: String,
    pub body: String,
    pub source_owner: Option<String>,
    pub source_branch: String,
    pub target_branch: String,
    pub draft: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InlineCommentRequest {
    pub commit_id: String,
    pub path: String,
    pub line: u32,
    pub side: String,
    pub body: String,
    pub in_reply_to: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PullRequestPage {
    pub items: Vec<PullRequestSummary>,
    pub page: u32,
    pub per_page: u32,
    pub has_next: bool,
    pub total_pages: Option<u32>,
    pub total_count: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthenticatedUser {
    pub login: String,
    pub name: Option<String>,
}
