#![deny(clippy::print_stdout, clippy::print_stderr)]

mod client;
mod credentials;
mod error;
mod github;
mod gitlab;
mod http_util;
mod target;
mod types;

pub use client::ReviewClient;
pub use credentials::ReviewCredentialStore;
pub use error::{Error, Result, ReviewError, ReviewResult};
pub use target::{ReviewTarget, default_api_base, detect_review_target};
pub use types::{
    CreatePullRequestRequest, MergePullRequestMethod, PullRequestDetail, PullRequestState, PullRequestSummary,
    ReviewCheckRun, ReviewComment, ReviewDecision, ReviewProviderKind,
};
