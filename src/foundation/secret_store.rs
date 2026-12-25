use crate::foundation::{Error, Result, platform};
use parking_lot::Mutex;
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

type CredentialMap = BTreeMap<String, BTreeMap<String, String>>;

static CREDENTIALS_LOCK: Mutex<()> = Mutex::new(());

pub fn default_credentials_path() -> PathBuf {
    platform::config_dir().join("credentials.json")
}

fn validate_key<'a>(service: &'a str, account: &'a str) -> Result<(&'a str, &'a str)> {
    let svc = service.trim();
    let acct = account.trim();
    if svc.is_empty() {
        return Err(Error::InvalidInput("secret service identifier cannot be empty".to_string()));
    }
    if acct.is_empty() {
        return Err(Error::InvalidInput("secret account identifier cannot be empty".to_string()));
    }
    Ok((svc, acct))
}

fn read_map(path: &Path) -> Result<CredentialMap> {
    let content = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(CredentialMap::new()),
        Err(err) => return Err(Error::SecretStore(err.to_string())),
    };
    if content.trim().is_empty() {
        return Ok(CredentialMap::new());
    }
    serde_json::from_str(&content).map_err(|err| Error::SecretStore(err.to_string()))
}

fn write_map(path: &Path, map: &CredentialMap) -> Result<()> {
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent).map_err(|err| Error::SecretStore(err.to_string()))?;
    let json = serde_json::to_string_pretty(map).map_err(|err| Error::SecretStore(err.to_string()))?;
    let mut tmp = tempfile::Builder::new()
        .prefix(".credentials-")
        .suffix(".tmp")
        .tempfile_in(parent)
        .map_err(|err| Error::SecretStore(err.to_string()))?;
    set_private_permissions(tmp.as_file())?;
    tmp.write_all(json.as_bytes()).map_err(|err| Error::SecretStore(err.to_string()))?;
    tmp.as_file().sync_all().map_err(|err| Error::SecretStore(err.to_string()))?;
    tmp.persist(path).map_err(|err| Error::SecretStore(err.error.to_string()))?;
    Ok(())
}

#[cfg(unix)]
fn set_private_permissions(file: &fs::File) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    file.set_permissions(fs::Permissions::from_mode(0o600)).map_err(|err| Error::SecretStore(err.to_string()))
}

#[cfg(not(unix))]
fn set_private_permissions(_file: &fs::File) -> Result<()> {
    Ok(())
}

#[tracing::instrument(level = "debug", skip_all, fields(service = %service, account = %account))]
pub fn store_secret(service: &str, account: &str, secret: &str) -> Result<()> {
    store_secret_at(&default_credentials_path(), service, account, secret)
}

#[tracing::instrument(level = "debug", skip_all, fields(service = %service, account = %account))]
pub fn load_secret(service: &str, account: &str) -> Result<Option<String>> {
    load_secret_at(&default_credentials_path(), service, account)
}

#[tracing::instrument(level = "debug", skip_all, fields(service = %service, account = %account))]
pub fn delete_secret(service: &str, account: &str) -> Result<()> {
    delete_secret_at(&default_credentials_path(), service, account)
}

pub fn store_secret_at(path: &Path, service: &str, account: &str, secret: &str) -> Result<()> {
    let (svc, acct) = validate_key(service, account)?;
    if secret.trim().is_empty() {
        return Err(Error::InvalidInput("secret token value cannot be empty".to_string()));
    }
    let _guard = CREDENTIALS_LOCK.lock();
    let mut map = read_map(path)?;
    map.entry(svc.to_string()).or_default().insert(acct.to_string(), secret.to_string());
    write_map(path, &map)
}

pub fn load_secret_at(path: &Path, service: &str, account: &str) -> Result<Option<String>> {
    let (svc, acct) = validate_key(service, account)?;
    let _guard = CREDENTIALS_LOCK.lock();
    let map = read_map(path)?;
    Ok(map.get(svc).and_then(|accounts| accounts.get(acct)).cloned())
}

pub fn delete_secret_at(path: &Path, service: &str, account: &str) -> Result<()> {
    let (svc, acct) = validate_key(service, account)?;
    let _guard = CREDENTIALS_LOCK.lock();
    let mut map = read_map(path)?;
    let mut changed = false;
    if let Some(accounts) = map.get_mut(svc) {
        if accounts.remove(acct).is_some() {
            changed = true;
        }
        if accounts.is_empty() {
            map.remove(svc);
        }
    }
    if changed {
        write_map(path, &map)?;
    }
    Ok(())
}
