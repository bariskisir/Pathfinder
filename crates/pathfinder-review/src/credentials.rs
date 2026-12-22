//! OS keychain token storage wrapper for GitHub and GitLab review providers.

use crate::error::{ReviewError, ReviewResult};
use crate::types::ReviewProviderKind;
use pathfinder_core::{delete_secret, load_secret, store_secret};

const CREDENTIAL_SERVICE: &str = "pathfinder-review";

/// Manages personal access tokens in the host OS keychain (`Credential Manager`,
/// `Keychain`, or `Secret Service`), keyed by `(provider, host)`.
pub struct ReviewCredentialStore;

impl ReviewCredentialStore {
    /// Builds the canonical keychain account identifier for `(provider, host)`.
    pub fn account_key(provider: ReviewProviderKind, host: &str) -> String {
        format!("{}:{}", provider.slug(), host.trim().to_ascii_lowercase())
    }

    /// Saves or overwrites a review token in the OS keychain without persisting to settings files.
    pub fn store_token(provider: ReviewProviderKind, host: &str, token: &str) -> ReviewResult<()> {
        let acct = Self::account_key(provider, host);
        store_secret(CREDENTIAL_SERVICE, &acct, token)?;
        Ok(())
    }

    /// Loads a stored token, or returns `Err(ReviewError::MissingToken)` when none exists.
    pub fn load_token(provider: ReviewProviderKind, host: &str) -> ReviewResult<String> {
        let acct = Self::account_key(provider, host);
        load_secret(CREDENTIAL_SERVICE, &acct)?
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| ReviewError::MissingToken {
                provider: provider.label().to_string(),
                host: host.trim().to_string(),
            })
    }

    /// Returns `true` when a non-empty token exists in the OS keychain for `(provider, host)`.
    pub fn has_token(provider: ReviewProviderKind, host: &str) -> ReviewResult<bool> {
        let acct = Self::account_key(provider, host);
        Ok(load_secret(CREDENTIAL_SERVICE, &acct)?.is_some_and(|s| !s.trim().is_empty()))
    }

    /// Removes any saved token for `(provider, host)` from the OS keychain.
    pub fn delete_token(provider: ReviewProviderKind, host: &str) -> ReviewResult<()> {
        let acct = Self::account_key(provider, host);
        delete_secret(CREDENTIAL_SERVICE, &acct)?;
        Ok(())
    }
}
