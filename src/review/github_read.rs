use crate::review::error::{ReviewError, ReviewResult};
use crate::review::github_models::{
    GhCheckRunsResponse, GhCombinedStatus, GhComment, GhCommit, GhFile, GhPull, GhReview, GhUser, map_check_run,
    map_comment, map_commit, map_file, map_gh_pull, map_review,
};
use crate::review::github_search::{GhBranchItem, GhRepoMeta, GhSearchIssuesResponse, map_search_issue};
use crate::review::http_util::{
    make_agent, parse_link_pagination, percent_encode_path_segment, read_json_with_links, redact_secret,
    user_agent,
};
use crate::review::target::ReviewTarget;
use crate::review::types::{
    AuthenticatedUser, PullRequestDetail, PullRequestPage, PullRequestState, ReviewCheckRun,
};
use serde::de::DeserializeOwned;

fn gh_get_with_links<T: DeserializeOwned>(
    agent: &ureq::Agent,
    url: &str,
    token: &str,
) -> ReviewResult<(T, Option<String>)> {
    let resp = agent
        .get(url)
        .header("User-Agent", &user_agent())
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .header("Authorization", &format!("Bearer {token}"))
        .call()
        .map_err(|e| ReviewError::Network(redact_secret(&e.to_string(), token)))?;
    read_json_with_links(resp, token)
}

fn gh_get<T: DeserializeOwned>(agent: &ureq::Agent, url: &str, token: &str) -> ReviewResult<T> {
    Ok(gh_get_with_links(agent, url, token)?.0)
}

pub(crate) fn verify_token(api_base_url: &str, token: &str) -> ReviewResult<AuthenticatedUser> {
    let agent = make_agent();
    let url = format!("{}/user", api_base_url.trim_end_matches('/'));
    let user: GhUser = gh_get(&agent, &url, token)?;
    Ok(AuthenticatedUser { login: user.login, name: user.name })
}

pub(crate) fn list_pull_requests(
    target: &ReviewTarget,
    token: &str,
    state: PullRequestState,
    page: u32,
    per_page: u32,
    query: Option<&str>,
) -> ReviewResult<PullRequestPage> {
    let agent = make_agent();
    let page = page.max(1);
    let per_page = per_page.clamp(1, 100);
    let q_trimmed = query.map(str::trim).filter(|s| !s.is_empty());

    if q_trimmed.is_none() && matches!(state, PullRequestState::Open | PullRequestState::All) {
        let st = match state {
            PullRequestState::Open => "open",
            _ => "all",
        };
        let url = format!(
            "{}/repos/{}/{}/pulls?state={st}&sort=updated&direction=desc&per_page={per_page}&page={page}",
            target.api_base_url, target.owner, target.repo
        );
        let (pulls, link): (Vec<GhPull>, Option<String>) = gh_get_with_links(&agent, &url, token)?;
        let items = pulls.into_iter().map(map_gh_pull).collect();
        let (has_next, total_pages) = parse_link_pagination(link.as_deref());
        let resolved_total = total_pages.or((!has_next && page == 1).then_some(1));
        return Ok(PullRequestPage {
            items,
            page,
            per_page,
            has_next,
            total_pages: resolved_total,
            total_count: None,
        });
    }

    let state_qual = match state {
        PullRequestState::Open => " is:open",
        PullRequestState::Merged => " is:merged",
        PullRequestState::Closed => " is:closed is:unmerged",
        PullRequestState::All => "",
    };
    let mut search_q = format!("repo:{}/{}{} is:pr", target.owner, target.repo, state_qual);
    if let Some(q) = q_trimmed {
        search_q.push(' ');
        search_q.push_str(q);
    }
    let encoded_q = percent_encode_path_segment(&search_q);
    let url = format!(
        "{}/search/issues?q={encoded_q}&sort=updated&order=desc&per_page={per_page}&page={page}",
        target.api_base_url
    );
    let resp: GhSearchIssuesResponse = gh_get(&agent, &url, token)?;
    let capped_total = resp.total_count.min(1000);
    let total_pages = Some((capped_total as u32).div_ceil(per_page).max(1));
    let has_next = (page as u64 * per_page as u64) < capped_total;
    let items = resp.items.into_iter().map(map_search_issue).collect();
    Ok(PullRequestPage { items, page, per_page, has_next, total_pages, total_count: Some(resp.total_count) })
}

pub(crate) fn get_pull_request_detail(
    target: &ReviewTarget,
    token: &str,
    number: u64,
) -> ReviewResult<PullRequestDetail> {
    let agent = make_agent();
    let base = format!("{}/repos/{}/{}", target.api_base_url, target.owner, target.repo);
    let raw: GhPull = gh_get(&agent, &format!("{base}/pulls/{number}"), token)?;
    let body = raw.body.clone().unwrap_or_default();
    let mergeable = raw.mergeable;
    let mergeable_state = raw.mergeable_state.clone();
    let additions = raw.additions;
    let deletions = raw.deletions;
    let changed_files = raw.changed_files;
    let commits_count = raw.commits;
    let merged_by = raw.merged_by.as_ref().map(|u| u.login.clone());
    let merged_at = raw.merged_at.clone();
    let summary = map_gh_pull(raw);

    let comments =
        gh_get::<Vec<GhComment>>(&agent, &format!("{base}/issues/{number}/comments?per_page=100"), token)
            .unwrap_or_default()
            .into_iter()
            .map(map_comment)
            .collect();
    let review_comments =
        gh_get::<Vec<GhComment>>(&agent, &format!("{base}/pulls/{number}/comments?per_page=100"), token)
            .unwrap_or_default()
            .into_iter()
            .map(map_comment)
            .collect();
    let reviews = gh_get::<Vec<GhReview>>(&agent, &format!("{base}/pulls/{number}/reviews?per_page=100"), token)
        .unwrap_or_default()
        .into_iter()
        .map(map_review)
        .collect();
    let files = gh_get::<Vec<GhFile>>(&agent, &format!("{base}/pulls/{number}/files?per_page=100"), token)
        .unwrap_or_default()
        .into_iter()
        .map(map_file)
        .collect();
    let commits = gh_get::<Vec<GhCommit>>(&agent, &format!("{base}/pulls/{number}/commits?per_page=100"), token)
        .unwrap_or_default()
        .into_iter()
        .map(map_commit)
        .collect();

    let mut checks = Vec::new();
    if !summary.head_sha.is_empty() {
        if let Ok(parsed) = gh_get::<GhCheckRunsResponse>(
            &agent,
            &format!("{base}/commits/{}/check-runs?per_page=50", summary.head_sha),
            token,
        ) {
            checks.extend(parsed.check_runs.into_iter().map(map_check_run));
        }
        if let Ok(st) =
            gh_get::<GhCombinedStatus>(&agent, &format!("{base}/commits/{}/status", summary.head_sha), token)
        {
            for item in st.statuses {
                if !checks.iter().any(|c| c.name == item.context) {
                    let (status, conclusion) = match item.state.as_str() {
                        "success" => ("completed".to_string(), Some("success".to_string())),
                        "failure" | "error" => ("completed".to_string(), Some(item.state)),
                        _ => ("in_progress".to_string(), None),
                    };
                    checks.push(ReviewCheckRun {
                        name: item.context,
                        status,
                        conclusion,
                        html_url: item.target_url,
                        app_name: None,
                    });
                }
            }
        }
    }

    Ok(PullRequestDetail {
        summary,
        body,
        mergeable,
        mergeable_state,
        additions,
        deletions,
        changed_files,
        commits_count,
        merged_by,
        merged_at,
        comments,
        review_comments,
        reviews,
        files,
        commits,
        checks,
    })
}

pub(crate) fn get_repo_parent_and_default_branch(
    target: &ReviewTarget,
    token: &str,
) -> ReviewResult<(Option<String>, Option<ReviewTarget>)> {
    let agent = make_agent();
    let url = format!("{}/repos/{}/{}", target.api_base_url, target.owner, target.repo);
    let meta: GhRepoMeta = gh_get(&agent, &url, token)?;
    let parent_target = meta.parent.and_then(|par| {
        let p_owner = par.owner.map(|u| u.login).filter(|s| !s.trim().is_empty())?;
        if par.name.trim().is_empty() {
            return None;
        }
        Some(ReviewTarget {
            provider: target.provider,
            host: target.host.clone(),
            api_base_url: target.api_base_url.clone(),
            project_path: format!("{p_owner}/{}", par.name),
            owner: p_owner,
            repo: par.name,
            remote_name: "upstream".to_string(),
        })
    });
    Ok((meta.default_branch.filter(|s| !s.trim().is_empty()), parent_target))
}

pub(crate) fn list_repo_branches(target: &ReviewTarget, token: &str) -> ReviewResult<Vec<String>> {
    let agent = make_agent();
    let url = format!("{}/repos/{}/{}/branches?per_page=100", target.api_base_url, target.owner, target.repo);
    let items: Vec<GhBranchItem> = gh_get(&agent, &url, token)?;
    Ok(items.into_iter().map(|b| b.name).filter(|s| !s.trim().is_empty()).collect())
}
