use crate::review::github_models::{GhLabel, GhUser};
use crate::review::types::{PullRequestLabel, PullRequestState, PullRequestSummary};
use serde::Deserialize;

#[derive(Deserialize, Default)]
#[serde(default)]
pub(crate) struct GhRepoParent {
    pub(crate) name: String,
    pub(crate) owner: Option<GhUser>,
    pub(crate) default_branch: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub(crate) struct GhRepoMeta {
    pub(crate) default_branch: Option<String>,
    pub(crate) parent: Option<GhRepoParent>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub(crate) struct GhBranchItem {
    pub(crate) name: String,
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub(crate) struct GhSearchPullRef {
    pub(crate) merged_at: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub(crate) struct GhSearchIssueItem {
    pub(crate) number: u64,
    pub(crate) title: String,
    pub(crate) state: String,
    pub(crate) user: Option<GhUser>,
    pub(crate) html_url: String,
    pub(crate) created_at: String,
    pub(crate) updated_at: String,
    pub(crate) draft: bool,
    pub(crate) labels: Vec<GhLabel>,
    pub(crate) pull_request: Option<GhSearchPullRef>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub(crate) struct GhSearchIssuesResponse {
    pub(crate) total_count: u64,
    pub(crate) items: Vec<GhSearchIssueItem>,
}

pub(crate) fn map_search_issue(item: GhSearchIssueItem) -> PullRequestSummary {
    let is_merged = item.pull_request.and_then(|p| p.merged_at).is_some();
    let state = if is_merged {
        PullRequestState::Merged
    } else if item.state.eq_ignore_ascii_case("closed") {
        PullRequestState::Closed
    } else {
        PullRequestState::Open
    };
    let author = item.user.map_or_else(|| "unknown".to_string(), |u| u.login);
    PullRequestSummary {
        number: item.number,
        title: item.title,
        state,
        author: author.clone(),
        source_branch: String::new(),
        source_owner: author,
        head_repo_clone_url: None,
        is_fork: false,
        target_branch: String::new(),
        web_url: item.html_url,
        created_at: item.created_at,
        updated_at: item.updated_at,
        draft: item.draft,
        head_sha: String::new(),
        labels: item.labels.into_iter().map(|l| PullRequestLabel { name: l.name, color: l.color }).collect(),
        requested_reviewers: Vec::new(),
    }
}
