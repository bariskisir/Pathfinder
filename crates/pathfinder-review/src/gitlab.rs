//! GitLab REST v4 API client for Merge Requests, discussions, approvals, and merges.

use crate::error::{ReviewError, ReviewResult};
use crate::http_util::{
    make_agent, percent_encode_path_segment, read_json_response, redact_secret, user_agent,
};
use crate::target::ReviewTarget;
use crate::types::{
    CreatePullRequestRequest, MergePullRequestMethod, PullRequestDetail, PullRequestState,
    PullRequestSummary, ReviewCheckRun, ReviewComment, ReviewDecision,
};
use serde::Deserialize;
use serde_json::json;

#[derive(Debug, Deserialize)]
struct GlAuthor {
    username: String,
}

#[derive(Debug, Deserialize)]
struct GlPipeline {
    status: String,
}

#[derive(Debug, Deserialize)]
struct GlMergeRequest {
    iid: u64,
    title: String,
    state: String,
    author: Option<GlAuthor>,
    source_branch: String,
    target_branch: String,
    #[serde(default)]
    web_url: String,
    #[serde(default)]
    updated_at: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    sha: Option<String>,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    merge_status: Option<String>,
    #[serde(default)]
    head_pipeline: Option<GlPipeline>,
}

#[derive(Debug, Deserialize)]
struct GlNote {
    id: u64,
    author: Option<GlAuthor>,
    #[serde(default)]
    body: String,
    #[serde(default)]
    created_at: String,
    #[serde(default)]
    system: bool,
}

fn map_gl_mr(raw: &GlMergeRequest) -> PullRequestSummary {
    let state = match raw.state.to_ascii_lowercase().as_str() {
        "merged" => PullRequestState::Merged,
        "closed" => PullRequestState::Closed,
        _ => PullRequestState::Open,
    };
    PullRequestSummary {
        number: raw.iid,
        title: raw.title.clone(),
        state,
        author: raw
            .author
            .as_ref()
            .map_or_else(|| "unknown".to_string(), |a| a.username.clone()),
        source_branch: raw.source_branch.clone(),
        target_branch: raw.target_branch.clone(),
        web_url: raw.web_url.clone(),
        updated_at: raw.updated_at.clone(),
        draft: raw.draft,
        head_sha: raw.sha.clone().unwrap_or_default(),
    }
}

pub(crate) fn list_pull_requests(
    target: &ReviewTarget,
    token: &str,
    state: PullRequestState,
) -> ReviewResult<Vec<PullRequestSummary>> {
    let agent = make_agent();
    let proj = percent_encode_path_segment(&target.project_path);
    let gl_state = match state {
        PullRequestState::Open => "opened",
        PullRequestState::Closed => "closed",
        PullRequestState::Merged => "merged",
    };
    let url = format!(
        "{}/projects/{proj}/merge_requests?state={gl_state}&per_page=50",
        target.api_base_url
    );
    let resp = agent
        .get(&url)
        .header("User-Agent", &user_agent())
        .header("PRIVATE-TOKEN", token)
        .call()
        .map_err(|e| ReviewError::Network(redact_secret(&e.to_string(), token)))?;
    let mrs: Vec<GlMergeRequest> = read_json_response(resp, token)?;
    Ok(mrs.iter().map(map_gl_mr).collect())
}

pub(crate) fn get_pull_request_detail(
    target: &ReviewTarget,
    token: &str,
    number: u64,
) -> ReviewResult<PullRequestDetail> {
    let agent = make_agent();
    let ua = user_agent();
    let proj = percent_encode_path_segment(&target.project_path);

    let mr_url = format!(
        "{}/projects/{proj}/merge_requests/{number}",
        target.api_base_url
    );
    let mr_resp = agent
        .get(&mr_url)
        .header("User-Agent", &ua)
        .header("PRIVATE-TOKEN", token)
        .call()
        .map_err(|e| ReviewError::Network(redact_secret(&e.to_string(), token)))?;
    let raw_mr: GlMergeRequest = read_json_response(mr_resp, token)?;
    let summary = map_gl_mr(&raw_mr);
    let body = raw_mr.description.unwrap_or_default();
    let mergeable = raw_mr.merge_status.as_deref().map(|s| s == "can_be_merged");
    let checks = raw_mr
        .head_pipeline
        .map(|pipe| {
            vec![ReviewCheckRun {
                name: "pipeline".to_string(),
                status: pipe.status.clone(),
                conclusion: Some(pipe.status),
            }]
        })
        .unwrap_or_default();

    let notes_url = format!(
        "{}/projects/{proj}/merge_requests/{number}/notes?per_page=100&sort=asc",
        target.api_base_url
    );
    let notes_resp = agent
        .get(&notes_url)
        .header("User-Agent", &ua)
        .header("PRIVATE-TOKEN", token)
        .call()
        .map_err(|e| ReviewError::Network(redact_secret(&e.to_string(), token)))?;
    let raw_notes: Vec<GlNote> = read_json_response(notes_resp, token).unwrap_or_default();
    let comments = raw_notes
        .into_iter()
        .filter(|n| !n.system)
        .map(|n| ReviewComment {
            id: n.id,
            author: n
                .author
                .map_or_else(|| "unknown".to_string(), |a| a.username),
            body: n.body,
            created_at: n.created_at,
            path: None,
            line: None,
        })
        .collect();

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
    let proj = percent_encode_path_segment(&target.project_path);
    let url = format!("{}/projects/{proj}/merge_requests", target.api_base_url);
    let title = if req.draft && !req.title.trim().starts_with("Draft:") {
        format!("Draft: {}", req.title.trim())
    } else {
        req.title.trim().to_string()
    };
    let resp = agent
        .post(&url)
        .header("User-Agent", &user_agent())
        .header("PRIVATE-TOKEN", token)
        .send_json(json!({
            "source_branch": req.source_branch.trim(),
            "target_branch": req.target_branch.trim(),
            "title": title,
            "description": req.body,
        }))
        .map_err(|e| ReviewError::Network(redact_secret(&e.to_string(), token)))?;
    let mr: GlMergeRequest = read_json_response(resp, token)?;
    Ok(map_gl_mr(&mr))
}

pub(crate) fn post_comment(
    target: &ReviewTarget,
    token: &str,
    number: u64,
    body: &str,
) -> ReviewResult<()> {
    let agent = make_agent();
    let proj = percent_encode_path_segment(&target.project_path);
    let url = format!(
        "{}/projects/{proj}/merge_requests/{number}/notes",
        target.api_base_url
    );
    let resp = agent
        .post(&url)
        .header("User-Agent", &user_agent())
        .header("PRIVATE-TOKEN", token)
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
    let proj = percent_encode_path_segment(&target.project_path);
    match decision {
        ReviewDecision::Approve => {
            let agent = make_agent();
            let url = format!(
                "{}/projects/{proj}/merge_requests/{number}/approve",
                target.api_base_url
            );
            let resp = agent
                .post(&url)
                .header("User-Agent", &user_agent())
                .header("PRIVATE-TOKEN", token)
                .send_empty()
                .map_err(|e| ReviewError::Network(redact_secret(&e.to_string(), token)))?;
            let _: serde_json::Value = read_json_response(resp, token)?;
            if let Some(txt) = body.map(str::trim).filter(|s| !s.is_empty()) {
                post_comment(target, token, number, txt)?;
            }
            Ok(())
        }
        ReviewDecision::RequestChanges | ReviewDecision::Comment => {
            let msg = body.map(str::trim).filter(|s| !s.is_empty()).unwrap_or(
                if decision == ReviewDecision::RequestChanges {
                    "Requested changes"
                } else {
                    "Reviewed"
                },
            );
            post_comment(target, token, number, msg)
        }
    }
}

pub(crate) fn merge_pull_request(
    target: &ReviewTarget,
    token: &str,
    number: u64,
    method: MergePullRequestMethod,
) -> ReviewResult<()> {
    let agent = make_agent();
    let proj = percent_encode_path_segment(&target.project_path);
    let url = format!(
        "{}/projects/{proj}/merge_requests/{number}/merge",
        target.api_base_url
    );
    let squash = matches!(method, MergePullRequestMethod::Squash);
    let resp = agent
        .put(&url)
        .header("User-Agent", &user_agent())
        .header("PRIVATE-TOKEN", token)
        .send_json(json!({ "squash": squash }))
        .map_err(|e| ReviewError::Network(redact_secret(&e.to_string(), token)))?;
    let _: serde_json::Value = read_json_response(resp, token)?;
    Ok(())
}
