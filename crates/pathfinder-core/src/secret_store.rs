//! OS-native credential / secret storage helpers backed by platform keychains.

use crate::{Error, Result};

fn validate_key<'a>(service: &'a str, account: &'a str) -> Result<(&'a str, &'a str)> {
    let svc = service.trim();
    let acct = account.trim();
    if svc.is_empty() {
        return Err(Error::InvalidInput(
            "secret service identifier cannot be empty".to_string(),
        ));
    }
    if acct.is_empty() {
        return Err(Error::InvalidInput(
            "secret account identifier cannot be empty".to_string(),
        ));
    }
    Ok((svc, acct))
}

/// Stores `secret` in the host OS credential vault (`Credential Manager`, `Keychain`, or `Secret Service`).
#[tracing::instrument(level = "debug", skip_all, fields(service = %service, account = %account))]
pub fn store_secret(service: &str, account: &str, secret: &str) -> Result<()> {
    let (svc, acct) = validate_key(service, account)?;
    if secret.trim().is_empty() {
        return Err(Error::InvalidInput(
            "secret token value cannot be empty".to_string(),
        ));
    }
    platform_store(svc, acct, secret)
}

/// Loads a stored secret from the host OS credential vault, returning `Ok(None)` when absent.
#[tracing::instrument(level = "debug", skip_all, fields(service = %service, account = %account))]
pub fn load_secret(service: &str, account: &str) -> Result<Option<String>> {
    let (svc, acct) = validate_key(service, account)?;
    platform_load(svc, acct)
}

/// Deletes a stored secret from the host OS credential vault (idempotent when missing).
#[tracing::instrument(level = "debug", skip_all, fields(service = %service, account = %account))]
pub fn delete_secret(service: &str, account: &str) -> Result<()> {
    let (svc, acct) = validate_key(service, account)?;
    platform_delete(svc, acct)
}

#[cfg(any(target_os = "windows", target_os = "macos", target_os = "linux"))]
fn platform_store(service: &str, account: &str, secret: &str) -> Result<()> {
    let entry =
        keyring::Entry::new(service, account).map_err(|e| Error::SecretStore(e.to_string()))?;
    entry
        .set_password(secret)
        .map_err(|e| Error::SecretStore(e.to_string()))
}

#[cfg(any(target_os = "windows", target_os = "macos", target_os = "linux"))]
fn platform_load(service: &str, account: &str) -> Result<Option<String>> {
    let entry =
        keyring::Entry::new(service, account).map_err(|e| Error::SecretStore(e.to_string()))?;
    match entry.get_password() {
        Ok(val) => Ok(Some(val)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(e) => Err(Error::SecretStore(e.to_string())),
    }
}

#[cfg(any(target_os = "windows", target_os = "macos", target_os = "linux"))]
fn platform_delete(service: &str, account: &str) -> Result<()> {
    let entry =
        keyring::Entry::new(service, account).map_err(|e| Error::SecretStore(e.to_string()))?;
    match entry.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(Error::SecretStore(e.to_string())),
    }
}

#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
fn platform_store(_service: &str, _account: &str, _secret: &str) -> Result<()> {
    Err(Error::SecretStore(
        "OS credential storage is not supported on this platform".to_string(),
    ))
}

#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
fn platform_load(_service: &str, _account: &str) -> Result<Option<String>> {
    Err(Error::SecretStore(
        "OS credential storage is not supported on this platform".to_string(),
    ))
}

#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
fn platform_delete(_service: &str, _account: &str) -> Result<()> {
    Err(Error::SecretStore(
        "OS credential storage is not supported on this platform".to_string(),
    ))
}
