use crate::foundation::ReviewProviderConfig;
use crate::git::{FileDiff, HostingProvider, RemoteInfo, parse_remote_url, parse_unified_diff};
use crate::review::error::{ReviewError, ReviewResult};
use crate::review::types::{PullRequestFile, ReviewProviderKind};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewTarget {
    pub provider: ReviewProviderKind,
    pub host: String,
    pub api_base_url: String,
    pub owner: String,
    pub repo: String,
    pub project_path: String,
    pub remote_name: String,
}

pub fn detect_review_target(
    remote_name: &str,
    remote_url: &str,
    custom_provider: Option<ReviewProviderKind>,
    custom_api_base: Option<&str>,
) -> ReviewResult<ReviewTarget> {
    let parsed =
        parse_remote_url(remote_url).ok_or_else(|| ReviewError::UnsupportedHost(remote_url.trim().to_string()))?;

    let provider = match custom_provider {
        Some(explicit) => explicit,
        None => match parsed.provider {
            HostingProvider::GitHub => ReviewProviderKind::GitHub,
            HostingProvider::Bitbucket => {
                return Err(ReviewError::UnsupportedProvider(HostingProvider::Bitbucket.label().to_string()));
            }
            HostingProvider::GitLab => {
                return Err(ReviewError::UnsupportedProvider(HostingProvider::GitLab.label().to_string()));
            }
            _ => return Err(ReviewError::UnsupportedHost(parsed.host)),
        },
    };

    if !provider.is_implemented() {
        return Err(ReviewError::UnsupportedProvider(provider.label().to_string()));
    }

    let owner = parsed
        .owner
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| ReviewError::UnsupportedHost(remote_url.trim().to_string()))?;
    let repo = parsed
        .repo
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| ReviewError::UnsupportedHost(remote_url.trim().to_string()))?;
    let project_path = format!("{owner}/{repo}");

    let api_base_url = if let Some(custom) = custom_api_base.map(str::trim).filter(|s| !s.is_empty()) {
        custom.trim_end_matches('/').to_string()
    } else {
        default_api_base(provider, &parsed.host)
    };

    Ok(ReviewTarget {
        provider,
        host: parsed.host,
        api_base_url,
        owner,
        repo,
        project_path,
        remote_name: remote_name.trim().to_string(),
    })
}

pub fn detect_github_targets(remotes: &[RemoteInfo], configs: &[ReviewProviderConfig]) -> Vec<ReviewTarget> {
    let mut ordered: Vec<&RemoteInfo> = Vec::with_capacity(remotes.len());
    for preferred in ["upstream", "origin"] {
        if let Some(r) = remotes.iter().find(|r| r.name == preferred) {
            ordered.push(r);
        }
    }
    for r in remotes {
        if r.name != "upstream" && r.name != "origin" {
            ordered.push(r);
        }
    }

    let mut targets = Vec::new();
    let mut seen_paths = HashSet::new();
    for remote in ordered {
        let host = parse_remote_url(&remote.fetch_url).map(|p| p.host);
        let cfg = host.as_deref().and_then(|h| configs.iter().find(|c| c.host.eq_ignore_ascii_case(h)));
        let custom_provider = cfg.and_then(|c| ReviewProviderKind::from_slug(&c.provider));
        let custom_api = cfg.and_then(|c| c.api_base_url.as_deref());
        if let Ok(target) = detect_review_target(&remote.name, &remote.fetch_url, custom_provider, custom_api)
            && seen_paths.insert(format!("{}:{}", target.host, target.project_path.to_ascii_lowercase()))
        {
            targets.push(target);
        }
    }
    targets
}

pub fn default_api_base(provider: ReviewProviderKind, host: &str) -> String {
    let h = host.trim().to_ascii_lowercase();
    match provider {
        ReviewProviderKind::GitHub => {
            if h == "github.com" {
                "https://api.github.com".to_string()
            } else {
                format!("https://{host}/api/v3")
            }
        }
        ReviewProviderKind::Bitbucket => format!("https://{host}/api/2.0"),
        ReviewProviderKind::GitLab => format!("https://{host}/api/v4"),
    }
}

fn sanitize_ref_segment(raw: &str, fallback: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut prev_dot = false;
    for ch in raw.trim().chars() {
        let valid = ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.');
        if !valid {
            if !out.ends_with('-') && !out.is_empty() {
                out.push('-');
            }
            prev_dot = false;
            continue;
        }
        if ch == '.' && prev_dot {
            continue;
        }
        prev_dot = ch == '.';
        out.push(ch);
    }
    let trimmed = out.trim_matches(|c| c == '.' || c == '-');
    let without_lock = trimmed.strip_suffix(".lock").unwrap_or(trimmed).trim_matches('.');
    if without_lock.is_empty() { fallback.to_string() } else { without_lock.to_string() }
}

pub fn pr_local_branch_name(author: &str, source_branch: &str) -> String {
    let clean_author = sanitize_ref_segment(author, "unknown");
    let parts: Vec<String> = source_branch
        .split(['/', '\\'])
        .filter(|seg| !seg.trim().is_empty())
        .map(|seg| sanitize_ref_segment(seg, "branch"))
        .filter(|seg| !seg.is_empty())
        .collect();
    let clean_branch = if parts.is_empty() { "pr-head".to_string() } else { parts.join("/") };
    format!("pr/{clean_author}/{clean_branch}")
}

pub fn parse_pr_file_patch(file: &PullRequestFile) -> Option<FileDiff> {
    let patch = file.patch.as_deref()?.trim_end();
    if patch.is_empty() {
        return None;
    }
    let old_path = file.previous_filename.as_deref().unwrap_or(&file.filename);
    let new_path = &file.filename;
    let old_header =
        if file.status == "added" { "--- /dev/null".to_string() } else { format!("--- a/{old_path}") };
    let new_header =
        if file.status == "removed" { "+++ /dev/null".to_string() } else { format!("+++ b/{new_path}") };
    let raw = format!("diff --git a/{old_path} b/{new_path}\n{old_header}\n{new_header}\n{patch}\n");
    let mut diffs = parse_unified_diff(&raw, true);
    diffs.drain(..).next().map(|mut d| {
        if file.status == "added" {
            d.is_new_file = true;
        } else if file.status == "removed" {
            d.is_deleted_file = true;
        } else if file.status == "renamed" {
            d.is_renamed = true;
        }
        d
    })
}
