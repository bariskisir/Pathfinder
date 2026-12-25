#![deny(clippy::print_stdout, clippy::print_stderr)]

mod client;
mod credentials;
mod error;
mod github_models;
mod github_read;
mod github_search;
mod github_write;
mod http_util;
mod oauth;
mod target;
mod types;

pub use client::ReviewClient;
pub use credentials::ReviewCredentialStore;
pub use error::{ReviewError, ReviewResult};
pub use oauth::{
    DeviceFlowChallenge, DevicePollOutcome, GITHUB_OAUTH_CLIENT_ID, poll_github_device_token,
    poll_github_device_token_at, start_github_device_flow, start_github_device_flow_at,
};
pub use target::{
    ReviewTarget, default_api_base, detect_github_targets, detect_review_target, parse_pr_file_patch,
    pr_local_branch_name,
};
pub use types::{
    AuthenticatedUser, CreatePullRequestRequest, InlineCommentRequest, MergePullRequestMethod,
    MergePullRequestRequest, PR_PAGE_SIZE, PullRequestCommit, PullRequestDetail, PullRequestFile,
    PullRequestLabel, PullRequestPage, PullRequestState, PullRequestSummary, ReviewCheckRun, ReviewComment,
    ReviewDecision, ReviewEntry, ReviewProviderKind,
};
