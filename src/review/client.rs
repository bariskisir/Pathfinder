use crate::review::error::{ReviewError, ReviewResult};
use crate::review::github_read;
use crate::review::github_write;
use crate::review::target::ReviewTarget;
use crate::review::types::{
    AuthenticatedUser, CreatePullRequestRequest, InlineCommentRequest, MergePullRequestRequest, PullRequestDetail,
    PullRequestPage, PullRequestState, PullRequestSummary, ReviewDecision, ReviewProviderKind,
};

#[derive(Clone)]
pub struct ReviewClient {
    target: ReviewTarget,
    token: String,
}

impl std::fmt::Debug for ReviewClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ReviewClient").field("target", &self.target).field("token", &"<REDACTED>").finish()
    }
}

impl ReviewClient {
    pub fn new(target: ReviewTarget, token: impl Into<String>) -> ReviewResult<Self> {
        if !target.provider.is_implemented() {
            return Err(ReviewError::UnsupportedProvider(target.provider.label().to_string()));
        }
        let token = token.into();
        if token.trim().is_empty() {
            return Err(ReviewError::MissingToken {
                provider: target.provider.label().to_string(),
                host: target.host,
            });
        }
        Ok(Self { target, token })
    }

    pub fn verify_token(
        provider: ReviewProviderKind,
        api_base_url: &str,
        token: &str,
    ) -> ReviewResult<AuthenticatedUser> {
        if !provider.is_implemented() {
            return Err(ReviewError::UnsupportedProvider(provider.label().to_string()));
        }
        if token.trim().is_empty() {
            return Err(ReviewError::InvalidInput("access token cannot be empty".to_string()));
        }
        github_read::verify_token(api_base_url, token.trim())
    }

    pub fn target(&self) -> &ReviewTarget {
        &self.target
    }

    pub fn list_pull_requests(
        &self,
        state: PullRequestState,
        page: u32,
        per_page: u32,
        query: Option<&str>,
    ) -> ReviewResult<PullRequestPage> {
        github_read::list_pull_requests(&self.target, &self.token, state, page, per_page, query)
    }

    pub fn get_pull_request_detail(&self, number: u64) -> ReviewResult<PullRequestDetail> {
        github_read::get_pull_request_detail(&self.target, &self.token, number)
    }

    pub fn create_pull_request(&self, req: &CreatePullRequestRequest) -> ReviewResult<PullRequestSummary> {
        if req.title.trim().is_empty()
            || req.source_branch.trim().is_empty()
            || req.target_branch.trim().is_empty()
        {
            return Err(ReviewError::InvalidInput(
                "title, source branch, and target branch are required".to_string(),
            ));
        }
        github_write::create_pull_request(&self.target, &self.token, req)
    }

    pub fn post_comment(&self, number: u64, body: &str) -> ReviewResult<()> {
        if body.trim().is_empty() {
            return Err(ReviewError::InvalidInput("comment body cannot be empty".to_string()));
        }
        github_write::post_comment(&self.target, &self.token, number, body)
    }

    pub fn post_inline_comment(&self, number: u64, req: &InlineCommentRequest) -> ReviewResult<()> {
        if req.body.trim().is_empty() {
            return Err(ReviewError::InvalidInput("comment body cannot be empty".to_string()));
        }
        if req.in_reply_to.is_none() && (req.path.trim().is_empty() || req.line == 0) {
            return Err(ReviewError::InvalidInput("file path and line number are required".to_string()));
        }
        github_write::post_inline_comment(&self.target, &self.token, number, req)
    }

    pub fn submit_review(&self, number: u64, decision: ReviewDecision, body: Option<&str>) -> ReviewResult<()> {
        if decision == ReviewDecision::RequestChanges && body.map(str::trim).is_none_or(str::is_empty) {
            return Err(ReviewError::InvalidInput(
                "review comment is required when requesting changes".to_string(),
            ));
        }
        github_write::submit_review(&self.target, &self.token, number, decision, body)
    }

    pub fn merge_pull_request(
        &self,
        number: u64,
        req: &MergePullRequestRequest,
        source_branch: Option<&str>,
        is_fork: bool,
    ) -> ReviewResult<()> {
        github_write::merge_pull_request(&self.target, &self.token, number, req, source_branch, is_fork)
    }

    pub fn update_pull_request_state(&self, number: u64, close: bool) -> ReviewResult<PullRequestSummary> {
        github_write::update_pull_request_state(&self.target, &self.token, number, close)
    }

    pub fn get_repo_parent_and_default_branch(&self) -> ReviewResult<(Option<String>, Option<ReviewTarget>)> {
        github_read::get_repo_parent_and_default_branch(&self.target, &self.token)
    }

    pub fn list_repo_branches(&self) -> ReviewResult<Vec<String>> {
        github_read::list_repo_branches(&self.target, &self.token)
    }
}
