//! GitHub REST v3 API client for Pull Requests, reviews, comments, checks, and merges.

use crate::error::{ReviewError, ReviewResult};
use crate::http_util::{make_agent, read_json_response, redact_secret, user_agent};
use crate::target::ReviewTarget;
use crate::types::{
    CreatePullRequestRequest, MergePullRequestMethod, PullRequestDetail, PullRequestState,
    PullRequestSummary, ReviewCheckRun, ReviewComment, ReviewDecision,
};
use serde::Deserialize;
use serde_json::json;

#[derive(Debug, Deserialize)]
struct GhUser {
    login: String,
}

#[derive(Debug, Deserialize)]
struct GhBranchRef {
    #[serde(rename = "ref")]
    name: String,
    #[serde(default)]
    sha: String,
}

#[derive(Debug, Deserialize)]
struct GhPull {
    number: u64,
    title: String,
    state: String,
    #[serde(default)]
    merged_at: Option<String>,
    user: Option<GhUser>,
    head: GhBranchRef,
    base: GhBranchRef,
    #[serde(default)]
    html_url: String,
    #[serde(default)]
    updated_at: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    mergeable: Option<bool>,
}

#[derive(Debug, Deserialize)]
struct GhComment {
    id: u64,
    user: Option<GhUser>,
    #[serde(default)]
    body: String,
    #[serde(default)]
    created_at: String,
    #[serde(default)]
    path: Option<String>,
    #[serde(default)]
    line: Option<u32>,
}

#[derive(Debug, Deserialize)]
struct GhCheckRunsResponse {
    #[serde(default)]
    check_runs: Vec<GhCheckRun>,
}

#[derive(Debug, Deserialize)]
struct GhCheckRun {
    name: String,
    status: String,
    #[serde(default)]
    conclusion: Option<String>,
}

fn map_gh_pull(raw: GhPull) -> PullRequestSummary {
    let state = if raw.merged_at.is_some() {
        PullRequestState::Merged
    } else if raw.state.eq_ignore_ascii_case("closed") {
        PullRequestState::Closed
    } else {
        PullRequestState::Open
    };
    PullRequestSummary {
        number: raw.number,
        title: raw.title,
        state,
        author: raw.user.map_or_else(|| "unknown".to_string(), |u| u.login),
        source_branch: raw.head.name,
        target_branch: raw.base.name,
        web_url: raw.html_url,
        updated_at: raw.updated_at,
        draft: raw.draft,
        head_sha: raw.head.sha,
    }
}

pub(crate) fn list_pull_requests(
    target: &ReviewTarget,
    token: &str,
    state: PullRequestState,
) -> ReviewResult<Vec<PullRequestSummary>> {
    let agent = make_agent();
    let api_state = match state {
        PullRequestState::Open => "open",
        PullRequestState::Closed | PullRequestState::Merged => "closed",
    };
    let url = format!(
        "{}/repos/{}/{}/pulls?state={api_state}&per_page=50",
        target.api_base_url, target.owner, target.repo
    );
    let resp = agent
        .get(&url)
        .header("User-Agent", &user_agent())
        .header("Accept", "application/vnd.github+json")
        .header("Authorization", &format!("Bearer {token}"))
        .call()
        .map_err(|e| ReviewError::Network(redact_secret(&e.to_string(), token)))?;

    let pulls: Vec<GhPull> = read_json_response(resp, token)?;
    let mapped = pulls
        .into_iter()
        .map(map_gh_pull)
        .filter(|pr| match state {
            PullRequestState::Merged => pr.state == PullRequestState::Merged,
            PullRequestState::Closed => pr.state == PullRequestState::Closed,
            PullRequestState::Open => pr.state == PullRequestState::Open,
        })
        .collect();
    Ok(mapped)
}

pub(crate) fn get_pull_request_detail(
    target: &ReviewTarget,
    token: &str,
    number: u64,
) -> ReviewResult<PullRequestDetail> {
    let agent = make_agent();
    let ua = user_agent();
    let auth = format!("Bearer {token}");

    let pr_url = format!(
        "{}/repos/{}/{}/pulls/{number}",
        target.api_base_url, target.owner, target.repo
    );
    let pr_resp = agent
        .get(&pr_url)
        .header("User-Agent", &ua)
        .header("Accept", "application/vnd.github+json")
        .header("Authorization", &auth)
        .call()
        .map_err(|e| ReviewError::Network(redact_secret(&e.to_string(), token)))?;
    let raw_pr: GhPull = read_json_response(pr_resp, token)?;
    let body = raw_pr.body.clone().unwrap_or_default();
    let mergeable = raw_pr.mergeable;
    let summary = map_gh_pull(raw_pr);

    let comments_url = format!(
        "{}/repos/{}/{}/issues/{number}/comments?per_page=100",
        target.api_base_url, target.owner, target.repo
    );
    let comments_resp = agent
        .get(&comments_url)
        .header("User-Agent", &ua)
        .header("Accept", "application/vnd.github+json")
        .header("Authorization", &auth)
        .call()
        .map_err(|e| ReviewError::Network(redact_secret(&e.to_string(), token)))?;
    let gh_comments: Vec<GhComment> = read_json_response(comments_resp, token).unwrap_or_default();
    let comments = gh_comments
        .into_iter()
        .map(|c| ReviewComment {
            id: c.id,
            author: c.user.map_or_else(|| "unknown".to_string(), |u| u.login),
            body: c.body,
            created_at: c.created_at,
            path: c.path,
            line: c.line,
        })
        .collect();

    let mut checks = Vec::new();
    if !summary.head_sha.is_empty() {
        let checks_url = format!(
            "{}/repos/{}/{}/commits/{}/check-runs?per_page=50",
            target.api_base_url, target.owner, target.repo, summary.head_sha
        );
        if let Ok(chk_resp) = agent
            .get(&checks_url)
            .header("User-Agent", &ua)
            .header("Accept", "application/vnd.github+json")
            .header("Authorization", &auth)
            .call()
            && let Ok(parsed) = read_json_response::<GhCheckRunsResponse>(chk_resp, token)
        {
            checks = parsed
                .check_runs
                .into_iter()
                .map(|r| ReviewCheckRun {
                    name: r.name,
                    status: r.status,
                    conclusion: r.conclusion,
                })
                .collect();
        }
    }

    Ok(PullRequestDetail {
        summary,
        body,
        mergeable,
        comments,
        checks,
    })
}

pub(crate) fn create_pull_request(
    target: &ReviewTarget,
    token: &str,
    req: &CreatePullRequestRequest,
) -> ReviewResult<PullRequestSummary> {
    let agent = make_agent();
    let url = format!(
        "{}/repos/{}/{}/pulls",
        target.api_base_url, target.owner, target.repo
    );
    let payload = json!({
        "title": req.title.trim(),
        "body": req.body,
        "head": req.source_branch.trim(),
        "base": req.target_branch.trim(),
        "draft": req.draft,
    });
    let resp = agent
        .post(&url)
        .header("User-Agent", &user_agent())
        .header("Accept", "application/vnd.github+json")
        .header("Authorization", &format!("Bearer {token}"))
        .send_json(&payload)
        .map_err(|e| ReviewError::Network(redact_secret(&e.to_string(), token)))?;
    let created: GhPull = read_json_response(resp, token)?;
    Ok(map_gh_pull(created))
}

pub(crate) fn post_comment(
    target: &ReviewTarget,
    token: &str,
    number: u64,
    body: &str,
) -> ReviewResult<()> {
    let agent = make_agent();
    let url = format!(
        "{}/repos/{}/{}/issues/{number}/comments",
        target.api_base_url, target.owner, target.repo
    );
    let resp = agent
        .post(&url)
        .header("User-Agent", &user_agent())
        .header("Accept", "application/vnd.github+json")
        .header("Authorization", &format!("Bearer {token}"))
        .send_json(json!({ "body": body.trim() }))
        .map_err(|e| ReviewError::Network(redact_secret(&e.to_string(), token)))?;
    let _: serde_json::Value = read_json_response(resp, token)?;
    Ok(())
}

pub(crate) fn submit_review(
    target: &ReviewTarget,
    token: &str,
    number: u64,
    decision: ReviewDecision,
    body: Option<&str>,
) -> ReviewResult<()> {
    let agent = make_agent();
    let event = match decision {
        ReviewDecision::Approve => "APPROVE",
        ReviewDecision::RequestChanges => "REQUEST_CHANGES",
        ReviewDecision::Comment => "COMMENT",
    };
    let url = format!(
        "{}/repos/{}/{}/pulls/{number}/reviews",
        target.api_base_url, target.owner, target.repo
    );
    let mut payload = json!({ "event": event });
    if let Some(txt) = body.map(str::trim).filter(|s| !s.is_empty()) {
        payload["body"] = json!(txt);
    }
    let resp = agent
        .post(&url)
        .header("User-Agent", &user_agent())
        .header("Accept", "application/vnd.github+json")
        .header("Authorization", &format!("Bearer {token}"))
        .send_json(&payload)
        .map_err(|e| ReviewError::Network(redact_secret(&e.to_string(), token)))?;
    let _: serde_json::Value = read_json_response(resp, token)?;
    Ok(())
}

pub(crate) fn merge_pull_request(
    target: &ReviewTarget,
    token: &str,
    number: u64,
    method: MergePullRequestMethod,
) -> ReviewResult<()> {
    let agent = make_agent();
    let merge_method = match method {
        MergePullRequestMethod::Merge => "merge",
        MergePullRequestMethod::Squash => "squash",
        MergePullRequestMethod::Rebase => "rebase",
    };
    let url = format!(
        "{}/repos/{}/{}/pulls/{number}/merge",
        target.api_base_url, target.owner, target.repo
    );
    let resp = agent
        .put(&url)
        .header("User-Agent", &user_agent())
        .header("Accept", "application/vnd.github+json")
        .header("Authorization", &format!("Bearer {token}"))
        .send_json(json!({ "merge_method": merge_method }))
        .map_err(|e| ReviewError::Network(redact_secret(&e.to_string(), token)))?;
    let _: serde_json::Value = read_json_response(resp, token)?;
    Ok(())
}
