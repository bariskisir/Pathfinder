//! Remote URL detection and API endpoint resolution for GitHub and GitLab repositories.

use crate::error::{ReviewError, ReviewResult};
use crate::types::ReviewProviderKind;
use pathfinder_git::{HostingProvider, parse_remote_url};
use serde::{Deserialize, Serialize};

/// Resolved repository and REST API target for integrated code review.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewTarget {
    pub provider: ReviewProviderKind,
    pub host: String,
    pub api_base_url: String,
    pub owner: String,
    pub repo: String,
    pub project_path: String,
}

/// Resolves a Git remote URL into a GitHub or GitLab [`ReviewTarget`].
///
/// Custom self-hosted enterprise instances can pass `custom_provider` and `custom_api_base`.
pub fn detect_review_target(
    remote_url: &str,
    custom_provider: Option<ReviewProviderKind>,
    custom_api_base: Option<&str>,
) -> ReviewResult<ReviewTarget> {
    let parsed = parse_remote_url(remote_url)
        .ok_or_else(|| ReviewError::UnsupportedHost(remote_url.trim().to_string()))?;

    let provider = match custom_provider {
        Some(explicit) => explicit,
        None => match parsed.provider {
            HostingProvider::GitHub => ReviewProviderKind::GitHub,
            HostingProvider::GitLab => ReviewProviderKind::GitLab,
            _ => return Err(ReviewError::UnsupportedHost(parsed.host)),
        },
    };

    let owner = parsed
        .owner
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| ReviewError::UnsupportedHost(remote_url.trim().to_string()))?;
    let repo = parsed
        .repo
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| ReviewError::UnsupportedHost(remote_url.trim().to_string()))?;
    let project_path = format!("{owner}/{repo}");

    let api_base_url =
        if let Some(custom) = custom_api_base.map(str::trim).filter(|s| !s.is_empty()) {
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
    })
}

/// Computes the canonical REST API base URL for `provider` and `host`.
pub fn default_api_base(provider: ReviewProviderKind, host: &str) -> String {
    let h = host.trim().to_ascii_lowercase();
    match provider {
        ReviewProviderKind::GitHub => {
            if h == "github.com" {
                "https://api.github.com".to_string()
            } else {
                format!("https://{h}/api/v3")
            }
        }
        ReviewProviderKind::GitLab => format!("https://{h}/api/v4"),
    }
}
