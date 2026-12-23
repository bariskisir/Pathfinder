use super::SshHostKeyStatus;
use super::SshHostVerificationPrompt;
use super::SshLookupTarget;
use super::parse::{
    KnownHostsMatch, SshStderrHints, SshUrlTarget, check_known_hosts_content, compute_sha256_fingerprint,
    friendly_key_type, is_valid_ssh_host, key_type_matches_label, known_hosts_host_token, normalize_fingerprint,
    normalize_ssh_path, parse_ssh_stderr_hints, parse_ssh_url, remove_plain_known_hosts_entries,
    resolve_user_home,
};
use crate::git::error::{GitError, GitResult};
use crate::git::repo::GitRepository;
use crate::git::runner::SystemGitRunner;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const SSH_CONFIG_TIMEOUT: Duration = Duration::from_secs(5);
const SSH_KEYSCAN_CONNECT_SECS: &str = "10";
const SSH_KEYSCAN_TIMEOUT: Duration = Duration::from_secs(15);
const SSH_KEYGEN_TIMEOUT: Duration = Duration::from_secs(5);

const DEFAULT_KEY_PREFERENCE: &[&str] =
    &["ssh-ed25519", "ecdsa-sha2-nistp256", "ecdsa-sha2-nistp384", "ecdsa-sha2-nistp521", "ssh-rsa"];

#[derive(Debug, Clone)]
struct ToolOutput {
    success: bool,
    exit_code: Option<i32>,
    stdout: String,
    stderr: String,
}

#[derive(Debug, Clone, Default)]
pub(super) struct ResolvedSshConfig {
    pub(super) hostname: Option<String>,
    pub(super) port: Option<u16>,
    pub(super) host_key_alias: Option<String>,
    pub(super) known_hosts_path: Option<PathBuf>,
    pub(super) host_key_algorithms: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub(super) struct SshCommandOverrides {
    pub(super) config_file: Option<PathBuf>,
    pub(super) known_hosts_file: Option<PathBuf>,
}

#[derive(Debug, Clone)]
pub(crate) struct ScannedHostKey {
    pub(crate) key_type: String,
    pub(crate) key_base64: String,
    pub(crate) fingerprint: String,
}

#[tracing::instrument(name = "ssh_host.probe", level = "debug", skip_all)]
pub fn probe_ssh_host_verification(
    target: &SshLookupTarget,
    stderr: &str,
    runner: &SystemGitRunner,
) -> GitResult<SshHostVerificationPrompt> {
    let hints = parse_ssh_stderr_hints(stderr);
    let url_target = resolve_target_from_lookup(target, &hints).ok_or_else(|| {
        GitError::InvalidInput("could not determine SSH host from remote URL or Git output".into())
    })?;

    let repo_ref = match target {
        SshLookupTarget::Url(_) => None,
        SshLookupTarget::Repo { repo, .. } => Some(repo),
    };
    let overrides = extract_ssh_command_overrides(repo_ref);
    let ssh_cfg = resolve_ssh_config(runner, &url_target.host, url_target.port, overrides.config_file.as_deref());

    let connect_host =
        ssh_cfg.hostname.filter(|h| is_valid_ssh_host(h)).unwrap_or_else(|| url_target.host.clone());
    let port = url_target.port.or(ssh_cfg.port).or(hints.port).unwrap_or(22);

    let known_hosts_label_host = ssh_cfg
        .host_key_alias
        .filter(|a| !a.eq_ignore_ascii_case("none") && is_valid_ssh_host(a))
        .unwrap_or_else(|| connect_host.clone());
    let known_hosts_entry_host = known_hosts_host_token(&known_hosts_label_host, port);
    let server_display = format!("{known_hosts_label_host}:{port}");

    let known_hosts_path = hints
        .offending_known_hosts
        .clone()
        .or(overrides.known_hosts_file)
        .or(ssh_cfg.known_hosts_path)
        .or_else(default_known_hosts_path)
        .ok_or_else(|| GitError::InvalidInput("could not determine user SSH known_hosts path".into()))?;

    let scanned = scan_host_keys(runner, &connect_host, port)?;
    let selected = select_best_key(&scanned, &hints, &ssh_cfg.host_key_algorithms).ok_or_else(|| {
        GitError::ParseError(format!("no usable SSH host keys returned by {connect_host}:{port}"))
    })?;

    let status = detect_known_hosts_status(
        runner,
        &known_hosts_path,
        &known_hosts_entry_host,
        &selected.key_type,
        &selected.key_base64,
        &hints,
    );

    let mut offending_hosts = hints.offending_hosts;
    if status == SshHostKeyStatus::Changed
        && !offending_hosts.iter().any(|h| h.eq_ignore_ascii_case(&known_hosts_entry_host))
    {
        offending_hosts.push(known_hosts_entry_host.clone());
    }

    Ok(SshHostVerificationPrompt {
        status,
        server_display,
        known_hosts_entry_host,
        key_type_display: friendly_key_type(&selected.key_type),
        key_type: selected.key_type.clone(),
        key_base64: selected.key_base64.clone(),
        fingerprint: selected.fingerprint.clone(),
        known_hosts_path,
        offending_hosts,
        details: stderr.trim().to_string(),
    })
}

#[tracing::instrument(name = "ssh_host.accept", level = "info", skip_all)]
pub fn accept_ssh_host_key(prompt: &SshHostVerificationPrompt, runner: &SystemGitRunner) -> GitResult<()> {
    validate_known_hosts_token(&prompt.known_hosts_entry_host, "host")?;
    validate_known_hosts_token(&prompt.key_type, "key type")?;
    validate_known_hosts_token(&prompt.key_base64, "public key")?;

    let kh_path = &prompt.known_hosts_path;
    if let Some(parent) = kh_path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(parent, fs::Permissions::from_mode(0o700));
        }
    }

    if prompt.status == SshHostKeyStatus::Changed && kh_path.exists() {
        let mut tokens_to_remove = vec![prompt.known_hosts_entry_host.clone()];
        for extra in &prompt.offending_hosts {
            if is_valid_ssh_host(extra) && !tokens_to_remove.iter().any(|t| t.eq_ignore_ascii_case(extra)) {
                tokens_to_remove.push(extra.clone());
            }
        }
        remove_existing_host_entries(kh_path, &tokens_to_remove, runner)?;
    }

    let existing = if kh_path.exists() { fs::read_to_string(kh_path)? } else { String::new() };

    if check_known_hosts_content(&existing, &prompt.known_hosts_entry_host, &prompt.key_type, &prompt.key_base64)
        == KnownHostsMatch::ExactMatch
    {
        return Ok(());
    }

    let entry_line = format!("{} {} {}\n", prompt.known_hosts_entry_host, prompt.key_type, prompt.key_base64);
    let mut updated = existing;
    if !updated.is_empty() && !updated.ends_with('\n') {
        updated.push('\n');
    }
    updated.push_str(&entry_line);
    fs::write(kh_path, updated)?;

    Ok(())
}

fn validate_known_hosts_token(token: &str, label: &str) -> GitResult<()> {
    if token.is_empty() || token.bytes().any(|b| b.is_ascii_whitespace() || b.is_ascii_control()) {
        return Err(GitError::InvalidInput(format!("invalid SSH {label} token for known_hosts")));
    }
    Ok(())
}

fn remove_existing_host_entries(kh_path: &Path, tokens: &[String], runner: &SystemGitRunner) -> GitResult<()> {
    let kh_str = kh_path.to_string_lossy().into_owned();
    if let Some(keygen) = find_ssh_tool(runner, "ssh-keygen") {
        for tok in tokens {
            let _ = run_tool_bounded(&keygen, &["-R", tok.as_str(), "-f", kh_str.as_str()], SSH_KEYGEN_TIMEOUT);
        }
    }

    if kh_path.exists() {
        let current = fs::read_to_string(kh_path)?;
        let cleaned = remove_plain_known_hosts_entries(&current, tokens);
        if cleaned != current {
            fs::write(kh_path, cleaned)?;
        }
    }
    Ok(())
}

#[path = "tools.rs"]
mod tools;
use tools::default_known_hosts_path;
pub(crate) use tools::find_ssh_tool;
use tools::run_tool_bounded;
#[path = "scan.rs"]
mod scan;
use scan::detect_known_hosts_status;
#[cfg(test)]
pub(crate) use scan::parse_keyscan_output;
use scan::scan_host_keys;
pub(crate) use scan::select_best_key;
#[path = "configuration.rs"]
mod configuration;
use configuration::extract_ssh_command_overrides;
#[cfg(test)]
pub(crate) use configuration::parse_ssh_command_flags;
#[cfg(test)]
pub(crate) use configuration::parse_ssh_dash_g_output;
use configuration::resolve_ssh_config;
#[path = "target.rs"]
mod target;
use target::resolve_target_from_lookup;
