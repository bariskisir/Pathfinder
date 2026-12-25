use crate::foundation::delete_secret;
use crate::foundation::load_secret;
use crate::foundation::store_secret;
use crate::review::error::{ReviewError, ReviewResult};
use crate::review::types::ReviewProviderKind;

const CREDENTIAL_SERVICE: &str = "pathfinder-review-v2";

pub struct ReviewCredentialStore;

impl ReviewCredentialStore {
    pub fn account_key(provider: ReviewProviderKind, host: &str) -> String {
        format!("{}:{}", provider.slug(), host.trim().to_ascii_lowercase())
    }

    pub fn store_token(provider: ReviewProviderKind, host: &str, token: &str) -> ReviewResult<()> {
        let acct = Self::account_key(provider, host);
        store_secret(CREDENTIAL_SERVICE, &acct, token)?;
        Ok(())
    }

    pub fn load_token(provider: ReviewProviderKind, host: &str) -> ReviewResult<String> {
        let acct = Self::account_key(provider, host);
        load_secret(CREDENTIAL_SERVICE, &acct)?.filter(|s| !s.trim().is_empty()).ok_or_else(|| {
            ReviewError::MissingToken { provider: provider.label().to_string(), host: host.trim().to_string() }
        })
    }

    pub fn has_token(provider: ReviewProviderKind, host: &str) -> ReviewResult<bool> {
        let acct = Self::account_key(provider, host);
        Ok(load_secret(CREDENTIAL_SERVICE, &acct)?.is_some_and(|s| !s.trim().is_empty()))
    }

    pub fn delete_token(provider: ReviewProviderKind, host: &str) -> ReviewResult<()> {
        let acct = Self::account_key(provider, host);
        delete_secret(CREDENTIAL_SERVICE, &acct)?;
        Ok(())
    }
}
