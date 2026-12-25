use crate::review::types::{
    PullRequestCommit, PullRequestFile, PullRequestLabel, PullRequestState, PullRequestSummary, ReviewCheckRun,
    ReviewComment, ReviewEntry,
};
use serde::Deserialize;

#[derive(Deserialize, Default)]
#[serde(default)]
pub(crate) struct GhUser {
    pub(crate) login: String,
    pub(crate) name: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub(crate) struct GhLabel {
    pub(crate) name: String,
    pub(crate) color: String,
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub(crate) struct GhRepo {
    pub(crate) clone_url: Option<String>,
    pub(crate) owner: Option<GhUser>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub(crate) struct GhBranchRef {
    #[serde(rename = "ref")]
    pub(crate) ref_name: String,
    pub(crate) sha: String,
    pub(crate) user: Option<GhUser>,
    pub(crate) repo: Option<GhRepo>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub(crate) struct GhPull {
    pub(crate) number: u64,
    pub(crate) title: String,
    pub(crate) state: String,
    pub(crate) user: Option<GhUser>,
    pub(crate) head: GhBranchRef,
    pub(crate) base: GhBranchRef,
    pub(crate) html_url: String,
    pub(crate) created_at: String,
    pub(crate) updated_at: String,
    pub(crate) draft: bool,
    pub(crate) body: Option<String>,
    pub(crate) mergeable: Option<bool>,
    pub(crate) mergeable_state: Option<String>,
    pub(crate) merged_at: Option<String>,
    pub(crate) merged_by: Option<GhUser>,
    pub(crate) additions: u32,
    pub(crate) deletions: u32,
    pub(crate) changed_files: u32,
    pub(crate) commits: u32,
    pub(crate) labels: Vec<GhLabel>,
    pub(crate) requested_reviewers: Vec<GhUser>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub(crate) struct GhComment {
    pub(crate) id: u64,
    pub(crate) user: Option<GhUser>,
    pub(crate) body: Option<String>,
    pub(crate) created_at: String,
    pub(crate) path: Option<String>,
    pub(crate) line: Option<u32>,
    pub(crate) original_line: Option<u32>,
    pub(crate) side: Option<String>,
    pub(crate) diff_hunk: Option<String>,
    pub(crate) in_reply_to_id: Option<u64>,
    pub(crate) html_url: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub(crate) struct GhReview {
    pub(crate) id: u64,
    pub(crate) user: Option<GhUser>,
    pub(crate) state: String,
    pub(crate) body: Option<String>,
    pub(crate) submitted_at: Option<String>,
    pub(crate) html_url: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub(crate) struct GhFile {
    pub(crate) filename: String,
    pub(crate) previous_filename: Option<String>,
    pub(crate) status: String,
    pub(crate) additions: u32,
    pub(crate) deletions: u32,
    pub(crate) changes: u32,
    pub(crate) patch: Option<String>,
    pub(crate) blob_url: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub(crate) struct GhCommitAuthor {
    pub(crate) name: String,
    pub(crate) date: String,
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub(crate) struct GhCommitInner {
    pub(crate) message: String,
    pub(crate) author: GhCommitAuthor,
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub(crate) struct GhCommit {
    pub(crate) sha: String,
    pub(crate) commit: GhCommitInner,
    pub(crate) author: Option<GhUser>,
    pub(crate) html_url: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub(crate) struct GhCheckApp {
    pub(crate) name: String,
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub(crate) struct GhCheckRun {
    pub(crate) name: String,
    pub(crate) status: String,
    pub(crate) conclusion: Option<String>,
    pub(crate) html_url: Option<String>,
    pub(crate) app: Option<GhCheckApp>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub(crate) struct GhCheckRunsResponse {
    pub(crate) check_runs: Vec<GhCheckRun>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub(crate) struct GhStatusItem {
    pub(crate) context: String,
    pub(crate) state: String,
    pub(crate) target_url: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub(crate) struct GhCombinedStatus {
    pub(crate) statuses: Vec<GhStatusItem>,
}

pub(crate) fn map_gh_pull(p: GhPull) -> PullRequestSummary {
    let state = if p.merged_at.is_some() {
        PullRequestState::Merged
    } else if p.state.eq_ignore_ascii_case("closed") {
        PullRequestState::Closed
    } else {
        PullRequestState::Open
    };
    let head_owner = p.head.user.as_ref().map(|u| u.login.as_str()).filter(|s| !s.is_empty());
    let base_owner = p.base.user.as_ref().map(|u| u.login.as_str()).filter(|s| !s.is_empty());
    let repo_owner = p.head.repo.as_ref().and_then(|r| r.owner.as_ref()).map(|u| u.login.as_str());
    let author = p.user.map_or_else(|| "unknown".to_string(), |u| u.login);
    let source_owner = head_owner.or(repo_owner).unwrap_or(&author).to_string();
    let is_fork = base_owner.is_some_and(|b| !b.eq_ignore_ascii_case(&source_owner));
    PullRequestSummary {
        number: p.number,
        title: p.title,
        state,
        author,
        source_branch: p.head.ref_name,
        source_owner,
        head_repo_clone_url: p.head.repo.and_then(|r| r.clone_url),
        is_fork,
        target_branch: p.base.ref_name,
        web_url: p.html_url,
        created_at: p.created_at,
        updated_at: p.updated_at,
        draft: p.draft,
        head_sha: p.head.sha,
        labels: p.labels.into_iter().map(|l| PullRequestLabel { name: l.name, color: l.color }).collect(),
        requested_reviewers: p.requested_reviewers.into_iter().map(|u| u.login).collect(),
    }
}

pub(crate) fn map_comment(c: GhComment) -> ReviewComment {
    ReviewComment {
        id: c.id,
        author: c.user.map_or_else(|| "unknown".to_string(), |u| u.login),
        body: c.body.unwrap_or_default(),
        created_at: c.created_at,
        path: c.path,
        line: c.line.or(c.original_line),
        side: c.side,
        diff_hunk: c.diff_hunk,
        in_reply_to_id: c.in_reply_to_id,
        html_url: c.html_url,
    }
}

pub(crate) fn map_review(r: GhReview) -> ReviewEntry {
    ReviewEntry {
        id: r.id,
        author: r.user.map_or_else(|| "unknown".to_string(), |u| u.login),
        state: r.state,
        body: r.body.unwrap_or_default(),
        submitted_at: r.submitted_at.unwrap_or_default(),
        html_url: r.html_url,
    }
}

pub(crate) fn map_file(f: GhFile) -> PullRequestFile {
    PullRequestFile {
        filename: f.filename,
        previous_filename: f.previous_filename,
        status: f.status,
        additions: f.additions,
        deletions: f.deletions,
        changes: f.changes,
        patch: f.patch,
        blob_url: f.blob_url,
    }
}

pub(crate) fn map_commit(c: GhCommit) -> PullRequestCommit {
    let short_sha = c.sha.chars().take(7).collect();
    let subject = c.commit.message.lines().next().unwrap_or_default().to_string();
    let author = c.author.map(|u| u.login).unwrap_or(c.commit.author.name);
    PullRequestCommit { sha: c.sha, short_sha, subject, author, date: c.commit.author.date, html_url: c.html_url }
}

pub(crate) fn map_check_run(r: GhCheckRun) -> ReviewCheckRun {
    ReviewCheckRun {
        name: r.name,
        status: r.status,
        conclusion: r.conclusion,
        html_url: r.html_url,
        app_name: r.app.map(|a| a.name),
    }
}
