//! Provider-agnostic pull request and merge request review client facade.

use crate::error::{ReviewError, ReviewResult};
use crate::github;
use crate::gitlab;
use crate::target::ReviewTarget;
use crate::types::{
    CreatePullRequestRequest, MergePullRequestMethod, PullRequestDetail, PullRequestState,
    PullRequestSummary, ReviewDecision, ReviewProviderKind,
};

/// Authenticated review client targeting a single resolved [`ReviewTarget`].
#[derive(Clone)]
pub struct ReviewClient {
    target: ReviewTarget,
    token: String,
}

impl std::fmt::Debug for ReviewClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ReviewClient")
            .field("target", &self.target)
            .field("token", &"<REDACTED>")
            .finish()
    }
}

impl ReviewClient {
    /// Constructs a new [`ReviewClient`], rejecting empty access tokens upfront.
    pub fn new(target: ReviewTarget, token: impl Into<String>) -> ReviewResult<Self> {
        let token = token.into();
        if token.trim().is_empty() {
            return Err(ReviewError::MissingToken {
                provider: target.provider.label().to_string(),
                host: target.host,
            });
        }
        Ok(Self { target, token })
    }

    /// Returns the resolved target metadata.
    pub fn target(&self) -> &ReviewTarget {
        &self.target
    }

    /// Lists pull/merge requests matching `state`.
    pub fn list_pull_requests(
        &self,
        state: PullRequestState,
    ) -> ReviewResult<Vec<PullRequestSummary>> {
        match self.target.provider {
            ReviewProviderKind::GitHub => {
                github::list_pull_requests(&self.target, &self.token, state)
            }
            ReviewProviderKind::GitLab => {
                gitlab::list_pull_requests(&self.target, &self.token, state)
            }
        }
    }

    /// Fetches full PR/MR body, comments, and CI check status.
    pub fn get_pull_request_detail(&self, number: u64) -> ReviewResult<PullRequestDetail> {
        match self.target.provider {
            ReviewProviderKind::GitHub => {
                github::get_pull_request_detail(&self.target, &self.token, number)
            }
            ReviewProviderKind::GitLab => {
                gitlab::get_pull_request_detail(&self.target, &self.token, number)
            }
        }
    }

    /// Creates a new pull request or merge request.
    pub fn create_pull_request(
        &self,
        req: &CreatePullRequestRequest,
    ) -> ReviewResult<PullRequestSummary> {
        if req.title.trim().is_empty()
            || req.source_branch.trim().is_empty()
            || req.target_branch.trim().is_empty()
        {
            return Err(ReviewError::InvalidInput(
                "title, source branch, and target branch are required".to_string(),
            ));
        }
        match self.target.provider {
            ReviewProviderKind::GitHub => {
                github::create_pull_request(&self.target, &self.token, req)
            }
            ReviewProviderKind::GitLab => {
                gitlab::create_pull_request(&self.target, &self.token, req)
            }
        }
    }

    /// Posts a general discussion comment on a PR/MR.
    pub fn post_comment(&self, number: u64, body: &str) -> ReviewResult<()> {
        if body.trim().is_empty() {
            return Err(ReviewError::InvalidInput(
                "comment body cannot be empty".to_string(),
            ));
        }
        match self.target.provider {
            ReviewProviderKind::GitHub => {
                github::post_comment(&self.target, &self.token, number, body)
            }
            ReviewProviderKind::GitLab => {
                gitlab::post_comment(&self.target, &self.token, number, body)
            }
        }
    }

    /// Submits a review verdict (`Approve`, `RequestChanges`, `Comment`) on a PR/MR.
    pub fn submit_review(
        &self,
        number: u64,
        decision: ReviewDecision,
        body: Option<&str>,
    ) -> ReviewResult<()> {
        match self.target.provider {
            ReviewProviderKind::GitHub => {
                github::submit_review(&self.target, &self.token, number, decision, body)
            }
            ReviewProviderKind::GitLab => {
                gitlab::submit_review(&self.target, &self.token, number, decision, body)
            }
        }
    }

    /// Merges an open pull request or merge request using `method`.
    pub fn merge_pull_request(
        &self,
        number: u64,
        method: MergePullRequestMethod,
    ) -> ReviewResult<()> {
        match self.target.provider {
            ReviewProviderKind::GitHub => {
                github::merge_pull_request(&self.target, &self.token, number, method)
            }
            ReviewProviderKind::GitLab => {
                gitlab::merge_pull_request(&self.target, &self.token, number, method)
            }
        }
    }
}
