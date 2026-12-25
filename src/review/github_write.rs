use crate::review::error::{ReviewError, ReviewResult};
use crate::review::github_models::map_gh_pull;
use crate::review::http_util::{
    ensure_success_response, make_agent, read_json_response, redact_secret, user_agent,
};
use crate::review::target::ReviewTarget;
use crate::review::types::{
    CreatePullRequestRequest, InlineCommentRequest, MergePullRequestMethod, MergePullRequestRequest,
    PullRequestSummary, ReviewDecision,
};
use serde_json::json;

fn post_json<T: serde::de::DeserializeOwned>(
    agent: &ureq::Agent,
    url: &str,
    token: &str,
    payload: &serde_json::Value,
) -> ReviewResult<T> {
    let resp = agent
        .post(url)
        .header("User-Agent", &user_agent())
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .header("Authorization", &format!("Bearer {token}"))
        .send_json(payload)
        .map_err(|e| ReviewError::Network(redact_secret(&e.to_string(), token)))?;
    read_json_response(resp, token)
}

pub(crate) fn create_pull_request(
    target: &ReviewTarget,
    token: &str,
    req: &CreatePullRequestRequest,
) -> ReviewResult<PullRequestSummary> {
    let agent = make_agent();
    let url = format!("{}/repos/{}/{}/pulls", target.api_base_url, target.owner, target.repo);
    let head = match req.source_owner.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(owner) if !owner.eq_ignore_ascii_case(&target.owner) => {
            format!("{owner}:{}", req.source_branch.trim())
        }
        _ => req.source_branch.trim().to_string(),
    };
    let payload = json!({
        "title": req.title.trim(),
        "body": req.body,
        "head": head,
        "base": req.target_branch.trim(),
        "draft": req.draft,
    });
    let created = post_json(&agent, &url, token, &payload)?;
    Ok(map_gh_pull(created))
}

pub(crate) fn post_comment(target: &ReviewTarget, token: &str, number: u64, body: &str) -> ReviewResult<()> {
    let agent = make_agent();
    let url = format!("{}/repos/{}/{}/issues/{number}/comments", target.api_base_url, target.owner, target.repo);
    let _: serde_json::Value = post_json(&agent, &url, token, &json!({ "body": body.trim() }))?;
    Ok(())
}

pub(crate) fn post_inline_comment(
    target: &ReviewTarget,
    token: &str,
    number: u64,
    req: &InlineCommentRequest,
) -> ReviewResult<()> {
    let agent = make_agent();
    let (url, payload) = if let Some(reply_id) = req.in_reply_to {
        (
            format!(
                "{}/repos/{}/{}/pulls/{number}/comments/{reply_id}/replies",
                target.api_base_url, target.owner, target.repo
            ),
            json!({ "body": req.body.trim() }),
        )
    } else {
        let side = if req.side.eq_ignore_ascii_case("LEFT") { "LEFT" } else { "RIGHT" };
        (
            format!("{}/repos/{}/{}/pulls/{number}/comments", target.api_base_url, target.owner, target.repo),
            json!({
                "body": req.body.trim(),
                "commit_id": req.commit_id.trim(),
                "path": req.path.trim(),
                "line": req.line,
                "side": side,
            }),
        )
    };
    let _: serde_json::Value = post_json(&agent, &url, token, &payload)?;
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
    let url = format!("{}/repos/{}/{}/pulls/{number}/reviews", target.api_base_url, target.owner, target.repo);
    let mut payload = json!({ "event": event });
    if let Some(txt) = body.map(str::trim).filter(|s| !s.is_empty()) {
        payload["body"] = json!(txt);
    }
    let _: serde_json::Value = post_json(&agent, &url, token, &payload)?;
    Ok(())
}

pub(crate) fn merge_pull_request(
    target: &ReviewTarget,
    token: &str,
    number: u64,
    req: &MergePullRequestRequest,
    source_branch: Option<&str>,
    is_fork: bool,
) -> ReviewResult<()> {
    let agent = make_agent();
    let merge_method = match req.method {
        MergePullRequestMethod::Merge => "merge",
        MergePullRequestMethod::Squash => "squash",
        MergePullRequestMethod::Rebase => "rebase",
    };
    let mut payload = json!({ "merge_method": merge_method });
    if let Some(title) = req.commit_title.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        payload["commit_title"] = json!(title);
    }
    if let Some(msg) = req.commit_message.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        payload["commit_message"] = json!(msg);
    }
    if let Some(sha) = req.head_sha.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        payload["sha"] = json!(sha);
    }
    let url = format!("{}/repos/{}/{}/pulls/{number}/merge", target.api_base_url, target.owner, target.repo);
    let resp = agent
        .put(&url)
        .header("User-Agent", &user_agent())
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .header("Authorization", &format!("Bearer {token}"))
        .send_json(&payload)
        .map_err(|e| ReviewError::Network(redact_secret(&e.to_string(), token)))?;
    let _: serde_json::Value = read_json_response(resp, token)?;

    if req.delete_remote_branch
        && !is_fork
        && let Some(branch) = source_branch.map(str::trim).filter(|b| !b.is_empty())
    {
        let encoded = branch
            .split('/')
            .map(crate::review::http_util::percent_encode_path_segment)
            .collect::<Vec<_>>()
            .join("/");
        let del_url =
            format!("{}/repos/{}/{}/git/refs/heads/{encoded}", target.api_base_url, target.owner, target.repo);
        let del_resp = agent
            .delete(&del_url)
            .header("User-Agent", &user_agent())
            .header("Accept", "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28")
            .header("Authorization", &format!("Bearer {token}"))
            .call();
        if let Ok(r) = del_resp {
            let _ = ensure_success_response(r, token);
        }
    }
    Ok(())
}

pub(crate) fn update_pull_request_state(
    target: &ReviewTarget,
    token: &str,
    number: u64,
    close: bool,
) -> ReviewResult<PullRequestSummary> {
    let agent = make_agent();
    let url = format!("{}/repos/{}/{}/pulls/{number}", target.api_base_url, target.owner, target.repo);
    let state = if close { "closed" } else { "open" };
    let resp = agent
        .patch(&url)
        .header("User-Agent", &user_agent())
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .header("Authorization", &format!("Bearer {token}"))
        .send_json(json!({ "state": state }))
        .map_err(|e| ReviewError::Network(redact_secret(&e.to_string(), token)))?;
    let updated = read_json_response(resp, token)?;
    Ok(map_gh_pull(updated))
}
