//! SSH tool discovery, bounded probing (`ssh -G`, `ssh-keyscan`, `ssh-keygen`),
//! and safe `known_hosts` updates.

use super::SshHostKeyStatus;
use super::SshHostVerificationPrompt;
use super::SshLookupTarget;
use super::parse::{
    KnownHostsMatch, SshStderrHints, SshUrlTarget, check_known_hosts_content,
    compute_sha256_fingerprint, friendly_key_type, is_valid_ssh_host, key_type_matches_label,
    known_hosts_host_token, normalize_fingerprint, normalize_ssh_path, parse_ssh_stderr_hints,
    parse_ssh_url, remove_plain_known_hosts_entries, resolve_user_home,
};
use crate::error::{GitError, GitResult};
use crate::repo::GitRepository;
use crate::runner::SystemGitRunner;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const SSH_CONFIG_TIMEOUT: Duration = Duration::from_secs(5);
const SSH_KEYSCAN_CONNECT_SECS: &str = "10";
const SSH_KEYSCAN_TIMEOUT: Duration = Duration::from_secs(15);
const SSH_KEYGEN_TIMEOUT: Duration = Duration::from_secs(5);

const DEFAULT_KEY_PREFERENCE: &[&str] = &[
    "ssh-ed25519",
    "ecdsa-sha2-nistp256",
    "ecdsa-sha2-nistp384",
    "ecdsa-sha2-nistp521",
    "ssh-rsa",
];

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

/// Probes the SSH server involved in a failed Git command and constructs a verified
/// [`SshHostVerificationPrompt`] ready to display to the user.
///
/// The displayed fingerprint is always computed directly from the exact public key
/// material that will be persisted to `known_hosts` if the user accepts.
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
    let ssh_cfg = resolve_ssh_config(
        runner,
        &url_target.host,
        url_target.port,
        overrides.config_file.as_deref(),
    );

    let connect_host = ssh_cfg
        .hostname
        .filter(|h| is_valid_ssh_host(h))
        .unwrap_or_else(|| url_target.host.clone());
    let port = url_target
        .port
        .or(ssh_cfg.port)
        .or(hints.port)
        .unwrap_or(22);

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
        .ok_or_else(|| {
            GitError::InvalidInput("could not determine user SSH known_hosts path".into())
        })?;

    let scanned = scan_host_keys(runner, &connect_host, port)?;
    let selected =
        select_best_key(&scanned, &hints, &ssh_cfg.host_key_algorithms).ok_or_else(|| {
            GitError::ParseError(format!(
                "no usable SSH host keys returned by {connect_host}:{port}"
            ))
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
        && !offending_hosts
            .iter()
            .any(|h| h.eq_ignore_ascii_case(&known_hosts_entry_host))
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

/// Persists an accepted SSH server host key to `prompt.known_hosts_path`.
///
/// When `prompt.status` is [`SshHostKeyStatus::Changed`], removes any conflicting
/// existing host entries (both hashed via `ssh-keygen -R` and plain text) before
/// appending the newly confirmed key.
#[tracing::instrument(name = "ssh_host.accept", level = "info", skip_all)]
pub fn accept_ssh_host_key(
    prompt: &SshHostVerificationPrompt,
    runner: &SystemGitRunner,
) -> GitResult<()> {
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
            if is_valid_ssh_host(extra)
                && !tokens_to_remove
                    .iter()
                    .any(|t| t.eq_ignore_ascii_case(extra))
            {
                tokens_to_remove.push(extra.clone());
            }
        }
        remove_existing_host_entries(kh_path, &tokens_to_remove, runner)?;
    }

    let existing = if kh_path.exists() {
        fs::read_to_string(kh_path)?
    } else {
        String::new()
    };

    if check_known_hosts_content(
        &existing,
        &prompt.known_hosts_entry_host,
        &prompt.key_type,
        &prompt.key_base64,
    ) == KnownHostsMatch::ExactMatch
    {
        return Ok(());
    }

    let entry_line = format!(
        "{} {} {}\n",
        prompt.known_hosts_entry_host, prompt.key_type, prompt.key_base64
    );
    let mut updated = existing;
    if !updated.is_empty() && !updated.ends_with('\n') {
        updated.push('\n');
    }
    updated.push_str(&entry_line);
    fs::write(kh_path, updated)?;

    Ok(())
}

fn validate_known_hosts_token(token: &str, label: &str) -> GitResult<()> {
    if token.is_empty()
        || token
            .bytes()
            .any(|b| b.is_ascii_whitespace() || b.is_ascii_control())
    {
        return Err(GitError::InvalidInput(format!(
            "invalid SSH {label} token for known_hosts"
        )));
    }
    Ok(())
}

fn remove_existing_host_entries(
    kh_path: &Path,
    tokens: &[String],
    runner: &SystemGitRunner,
) -> GitResult<()> {
    let kh_str = kh_path.to_string_lossy().into_owned();
    if let Some(keygen) = find_ssh_tool(runner, "ssh-keygen") {
        for tok in tokens {
            let _ = run_tool_bounded(
                &keygen,
                &["-R", tok.as_str(), "-f", kh_str.as_str()],
                SSH_KEYGEN_TIMEOUT,
            );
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

fn resolve_target_from_lookup(
    target: &SshLookupTarget,
    hints: &SshStderrHints,
) -> Option<SshUrlTarget> {
    match target {
        SshLookupTarget::Url(url) => parse_ssh_url(url).or_else(|| {
            hints.host.as_ref().map(|h| SshUrlTarget {
                host: h.clone(),
                port: hints.port,
            })
        }),
        SshLookupTarget::Repo {
            repo,
            remote,
            prefer_push_url,
        } => resolve_repo_ssh_target(repo, remote.as_deref(), *prefer_push_url, hints),
    }
}

fn pick_remote_url(r: &crate::repo::RemoteInfo, prefer_push_url: bool) -> &str {
    if prefer_push_url && !r.push_url.trim().is_empty() {
        r.push_url.as_str()
    } else if !r.fetch_url.trim().is_empty() {
        r.fetch_url.as_str()
    } else {
        r.push_url.as_str()
    }
}

fn resolve_repo_ssh_target(
    repo: &GitRepository,
    preferred_remote: Option<&str>,
    prefer_push_url: bool,
    hints: &SshStderrHints,
) -> Option<SshUrlTarget> {
    let remotes = repo.list_remotes().ok().unwrap_or_default();

    // 1. Explicit remote name (or direct URL, e.g. subtree/submodule add) provided by caller.
    if let Some(name) = preferred_remote {
        if let Some(parsed) = parse_ssh_url(name) {
            return Some(parsed);
        }
        if let Some(found) = remotes.iter().find(|r| r.name == name)
            && let Some(parsed) = parse_ssh_url(pick_remote_url(found, prefer_push_url))
        {
            return Some(parsed);
        }
    }

    // 2. If stderr named a specific host, prefer a remote matching that host.
    if let Some(hint_host) = &hints.host {
        for r in &remotes {
            if let Some(parsed) = parse_ssh_url(pick_remote_url(r, prefer_push_url))
                && parsed.host.eq_ignore_ascii_case(hint_host)
            {
                return Some(parsed);
            }
        }
    }

    // 3. Tracking remote for the current branch (`branch.<head>.remote`).
    if let Ok(Some(branch_name)) = current_branch_name(repo)
        && let Ok(Some(branch_remote)) = repo.config_get(&format!("branch.{branch_name}.remote"))
        && let Some(found) = remotes.iter().find(|r| r.name == branch_remote.trim())
        && let Some(parsed) = parse_ssh_url(pick_remote_url(found, prefer_push_url))
    {
        return Some(parsed);
    }

    // 4. `origin` remote if SSH.
    if let Some(origin) = remotes.iter().find(|r| r.name == "origin")
        && let Some(parsed) = parse_ssh_url(pick_remote_url(origin, prefer_push_url))
    {
        return Some(parsed);
    }

    // 5. Any configured SSH remote.
    for r in &remotes {
        if let Some(parsed) = parse_ssh_url(pick_remote_url(r, prefer_push_url)) {
            return Some(parsed);
        }
    }

    // 6. Submodule URLs from `.gitmodules` (e.g. `git submodule update`).
    if let Some(sub_target) = parse_first_ssh_submodule_url(repo, hints.host.as_deref()) {
        return Some(sub_target);
    }

    // 7. Fallback to host parsed directly from OpenSSH stderr.
    hints.host.as_ref().map(|h| SshUrlTarget {
        host: h.clone(),
        port: hints.port,
    })
}

fn current_branch_name(repo: &GitRepository) -> GitResult<Option<String>> {
    let out = repo.runner().run_raw(
        &crate::runner::GitCommandSpec::new(
            repo.root(),
            ["--no-optional-locks", "symbolic-ref", "--short", "HEAD"],
        )
        .silent(),
    )?;
    if out.success {
        let name = out.stdout_lossy().trim().to_string();
        Ok((!name.is_empty()).then_some(name))
    } else {
        Ok(None)
    }
}

fn parse_first_ssh_submodule_url(
    repo: &GitRepository,
    hint_host: Option<&str>,
) -> Option<SshUrlTarget> {
    let content = fs::read_to_string(repo.root().join(".gitmodules")).ok()?;
    let mut fallback = None;
    for raw_line in content.lines() {
        let line = raw_line.trim();
        if let Some((k, v)) = line.split_once('=')
            && k.trim().eq_ignore_ascii_case("url")
            && let Some(parsed) = parse_ssh_url(v.trim())
        {
            if hint_host.is_some_and(|h| parsed.host.eq_ignore_ascii_case(h)) {
                return Some(parsed);
            }
            if fallback.is_none() {
                fallback = Some(parsed);
            }
        }
    }
    fallback
}

fn extract_ssh_command_overrides(repo: Option<&GitRepository>) -> SshCommandOverrides {
    let cmd_str = std::env::var("GIT_SSH_COMMAND")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .or_else(|| {
            repo.and_then(|r| r.config_get("core.sshCommand").ok().flatten())
                .filter(|s| !s.trim().is_empty())
        });
    let Some(raw) = cmd_str else {
        return SshCommandOverrides::default();
    };
    parse_ssh_command_flags(&raw)
}

pub(crate) fn parse_ssh_command_flags(raw: &str) -> SshCommandOverrides {
    let tokens = split_simple_words(raw);
    let mut out = SshCommandOverrides::default();
    let mut i = 0usize;
    while i < tokens.len() {
        let tok = tokens[i].as_str();
        if tok == "-F" {
            if let Some(val) = tokens.get(i + 1) {
                out.config_file = Some(normalize_ssh_path(val));
                i += 2;
                continue;
            }
        } else if let Some(val) = tok.strip_prefix("-F")
            && !val.is_empty()
        {
            out.config_file = Some(normalize_ssh_path(val));
        } else if tok == "-o" {
            if let Some(opt) = tokens.get(i + 1) {
                apply_ssh_option(opt, &mut out);
                i += 2;
                continue;
            }
        } else if let Some(opt) = tok.strip_prefix("-o")
            && !opt.is_empty()
        {
            apply_ssh_option(opt, &mut out);
        }
        i += 1;
    }
    out
}

fn apply_ssh_option(opt: &str, out: &mut SshCommandOverrides) {
    let cleaned = opt.trim().trim_matches('"').trim_matches('\'');
    if let Some((k, v)) = cleaned.split_once('=')
        && k.trim().eq_ignore_ascii_case("UserKnownHostsFile")
    {
        let first = v.split_whitespace().next().unwrap_or("").trim();
        if !first.is_empty() && !first.eq_ignore_ascii_case("none") {
            out.known_hosts_file = Some(normalize_ssh_path(first));
        }
    }
}

fn split_simple_words(input: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut cur = String::new();
    let mut quote: Option<char> = None;
    for ch in input.chars() {
        match quote {
            Some(q) if ch == q => quote = None,
            Some(_) => cur.push(ch),
            None if ch == '"' || ch == '\'' => quote = Some(ch),
            None if ch.is_ascii_whitespace() => {
                if !cur.is_empty() {
                    words.push(std::mem::take(&mut cur));
                }
            }
            None => cur.push(ch),
        }
    }
    if !cur.is_empty() {
        words.push(cur);
    }
    words
}

fn resolve_ssh_config(
    runner: &SystemGitRunner,
    host_alias: &str,
    explicit_port: Option<u16>,
    config_file: Option<&Path>,
) -> ResolvedSshConfig {
    let Some(ssh_exe) = find_ssh_tool(runner, "ssh") else {
        return ResolvedSshConfig::default();
    };
    if !is_valid_ssh_host(host_alias) {
        return ResolvedSshConfig::default();
    }

    let mut args: Vec<String> = vec!["-G".to_string()];
    if let Some(cfg) = config_file {
        args.push("-F".to_string());
        args.push(cfg.to_string_lossy().into_owned());
    }
    if let Some(p) = explicit_port {
        args.push("-p".to_string());
        args.push(p.to_string());
    }
    args.push(host_alias.to_string());

    let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let Ok(out) = run_tool_bounded(&ssh_exe, &arg_refs, SSH_CONFIG_TIMEOUT) else {
        return ResolvedSshConfig::default();
    };
    if !out.success {
        return ResolvedSshConfig::default();
    }

    parse_ssh_dash_g_output(&out.stdout)
}

pub(crate) fn parse_ssh_dash_g_output(stdout: &str) -> ResolvedSshConfig {
    let mut cfg = ResolvedSshConfig::default();
    for line in stdout.lines() {
        let Some((key, val)) = line.trim().split_once(' ') else {
            continue;
        };
        let val = val.trim();
        if val.is_empty() {
            continue;
        }
        match key {
            "hostname" => cfg.hostname = Some(val.to_string()),
            "port" => cfg.port = val.parse::<u16>().ok(),
            "hostkeyalias" => cfg.host_key_alias = Some(val.to_string()),
            "userknownhostsfile" => {
                if let Some(first) = val
                    .split_whitespace()
                    .find(|p| !p.eq_ignore_ascii_case("none"))
                {
                    cfg.known_hosts_path = Some(normalize_ssh_path(first));
                }
            }
            "hostkeyalgorithms" => {
                cfg.host_key_algorithms = val
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
            }
            _ => {}
        }
    }
    cfg
}

fn scan_host_keys(
    runner: &SystemGitRunner,
    connect_host: &str,
    port: u16,
) -> GitResult<Vec<ScannedHostKey>> {
    if !is_valid_ssh_host(connect_host) {
        return Err(GitError::InvalidInput(format!(
            "invalid SSH hostname `{connect_host}`"
        )));
    }
    let keyscan_exe = find_ssh_tool(runner, "ssh-keyscan").ok_or_else(|| {
        GitError::InvalidInput(
            "ssh-keyscan executable not found in Git installation or PATH".into(),
        )
    })?;
    let port_str = port.to_string();
    let out = run_tool_bounded(
        &keyscan_exe,
        &[
            "-T",
            SSH_KEYSCAN_CONNECT_SECS,
            "-p",
            &port_str,
            connect_host,
        ],
        SSH_KEYSCAN_TIMEOUT,
    )?;

    let keys = parse_keyscan_output(&out.stdout);
    if keys.is_empty() {
        return Err(GitError::CommandFailed {
            command: format!("ssh-keyscan -p {port} {connect_host}"),
            exit_code: out.exit_code,
            stderr: if out.stderr.trim().is_empty() {
                format!("failed to retrieve SSH host key from {connect_host}:{port}")
            } else {
                out.stderr.trim().to_string()
            },
        });
    }
    Ok(keys)
}

pub(crate) fn parse_keyscan_output(stdout: &str) -> Vec<ScannedHostKey> {
    let mut keys = Vec::new();
    for raw_line in stdout.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut parts = line.split_whitespace();
        let Some(_host_col) = parts.next() else {
            continue;
        };
        let Some(key_type) = parts.next() else {
            continue;
        };
        let Some(key_base64) = parts.next() else {
            continue;
        };
        let Some(fingerprint) = compute_sha256_fingerprint(key_base64) else {
            continue;
        };
        keys.push(ScannedHostKey {
            key_type: key_type.to_string(),
            key_base64: key_base64.to_string(),
            fingerprint,
        });
    }
    keys
}

pub(crate) fn select_best_key<'a>(
    keys: &'a [ScannedHostKey],
    hints: &SshStderrHints,
    preferred_algorithms: &[String],
) -> Option<&'a ScannedHostKey> {
    if keys.is_empty() {
        return None;
    }

    // 1. Exact match with the fingerprint reported by OpenSSH stderr.
    if let Some(hint_fp) = &hints.fingerprint {
        let norm_hint = normalize_fingerprint(hint_fp);
        if let Some(found) = keys
            .iter()
            .find(|k| normalize_fingerprint(&k.fingerprint) == norm_hint)
        {
            return Some(found);
        }
    }

    // 2. Match the offending key type reported by OpenSSH stderr (e.g. `ED25519`, `RSA`).
    if let Some(offending_kind) = &hints.offending_key_type
        && let Some(found) = keys
            .iter()
            .find(|k| key_type_matches_label(&k.key_type, offending_kind))
    {
        return Some(found);
    }

    // 3. Follow OpenSSH `HostKeyAlgorithms` preference order.
    for alg in preferred_algorithms {
        if alg.contains("-cert") {
            continue;
        }
        if let Some(found) = keys.iter().find(|k| k.key_type == *alg) {
            return Some(found);
        }
        if (alg == "rsa-sha2-512" || alg == "rsa-sha2-256")
            && let Some(found) = keys.iter().find(|k| k.key_type == "ssh-rsa")
        {
            return Some(found);
        }
    }

    // 4. Built-in modern preference fallback.
    for alg in DEFAULT_KEY_PREFERENCE {
        if let Some(found) = keys.iter().find(|k| k.key_type == *alg) {
            return Some(found);
        }
    }

    keys.first()
}

fn detect_known_hosts_status(
    runner: &SystemGitRunner,
    known_hosts_path: &Path,
    host_token: &str,
    key_type: &str,
    key_base64: &str,
    hints: &SshStderrHints,
) -> SshHostKeyStatus {
    if hints.changed {
        return SshHostKeyStatus::Changed;
    }

    if let Ok(content) = fs::read_to_string(known_hosts_path) {
        match check_known_hosts_content(&content, host_token, key_type, key_base64) {
            KnownHostsMatch::Mismatch => return SshHostKeyStatus::Changed,
            KnownHostsMatch::ExactMatch => return SshHostKeyStatus::Unknown,
            KnownHostsMatch::Missing => {
                // Check hashed `|1|...` entries via `ssh-keygen -F` when present.
                if content.contains("|1|")
                    && has_mismatched_hashed_entry(
                        runner,
                        known_hosts_path,
                        host_token,
                        key_type,
                        key_base64,
                    )
                {
                    return SshHostKeyStatus::Changed;
                }
            }
        }
    }

    SshHostKeyStatus::Unknown
}

fn has_mismatched_hashed_entry(
    runner: &SystemGitRunner,
    known_hosts_path: &Path,
    host_token: &str,
    key_type: &str,
    key_base64: &str,
) -> bool {
    let Some(keygen) = find_ssh_tool(runner, "ssh-keygen") else {
        return false;
    };
    let kh_str = known_hosts_path.to_string_lossy().into_owned();
    let Ok(out) = run_tool_bounded(
        &keygen,
        &["-F", host_token, "-f", kh_str.as_str()],
        SSH_KEYGEN_TIMEOUT,
    ) else {
        return false;
    };
    if !out.success {
        return false;
    }
    let mut found_any = false;
    for raw_line in out.stdout.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut parts = line.split_whitespace();
        let Some(_host_col) = parts.next() else {
            continue;
        };
        let Some(existing_type) = parts.next() else {
            continue;
        };
        let Some(existing_b64) = parts.next() else {
            continue;
        };
        found_any = true;
        if existing_type == key_type && existing_b64 == key_base64 {
            return false;
        }
    }
    found_any
}

fn default_known_hosts_path() -> Option<PathBuf> {
    resolve_user_home().map(|home| home.join(".ssh").join("known_hosts"))
}

/// Locates an OpenSSH CLI tool (`ssh`, `ssh-keyscan`, `ssh-keygen`) consistently with
/// the system Git installation.
pub(crate) fn find_ssh_tool(runner: &SystemGitRunner, tool: &str) -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        let exe_name = format!("{tool}.exe");
        // 1. Prefer OpenSSH bundled with the active Git for Windows installation.
        if let Some(bundled) = git_for_windows_usr_bin(runner.git_executable()) {
            let candidate = bundled.join(&exe_name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
        for root in [
            PathBuf::from(r"C:\Program Files\Git\usr\bin"),
            PathBuf::from(r"C:\Program Files (x86)\Git\usr\bin"),
        ] {
            let candidate = root.join(&exe_name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            let candidate = PathBuf::from(local)
                .join(r"Programs\Git\usr\bin")
                .join(&exe_name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
        // 2. Windows built-in OpenSSH.
        let win_ssh = PathBuf::from(r"C:\Windows\System32\OpenSSH").join(&exe_name);
        if win_ssh.is_file() {
            return Some(win_ssh);
        }
        // 3. PATH lookup.
        find_in_path(&exe_name)
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = runner;
        if let Some(found) = find_in_path(tool) {
            return Some(found);
        }
        for dir in ["/usr/bin", "/usr/local/bin", "/opt/homebrew/bin"] {
            let candidate = Path::new(dir).join(tool);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
        None
    }
}

#[cfg(target_os = "windows")]
fn git_for_windows_usr_bin(git_exe: &Path) -> Option<PathBuf> {
    let resolved = if git_exe.is_absolute() {
        git_exe.to_path_buf()
    } else {
        find_in_path("git.exe")?
    };
    let parent = resolved.parent()?;
    // `<Git>\cmd\git.exe` or `<Git>\bin\git.exe` -> `<Git>\usr\bin`
    let root = parent.parent()?;
    let usr_bin = root.join("usr").join("bin");
    if usr_bin.is_dir() {
        return Some(usr_bin);
    }
    // `<Git>\mingw64\bin\git.exe` -> `<Git>\usr\bin`
    let grand = root.parent()?;
    let grand_usr_bin = grand.join("usr").join("bin");
    grand_usr_bin.is_dir().then_some(grand_usr_bin)
}

fn find_in_path(binary_name: &str) -> Option<PathBuf> {
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(binary_name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

fn run_tool_bounded(exe: &Path, args: &[&str], timeout: Duration) -> GitResult<ToolOutput> {
    let start = Instant::now();
    let mut cmd = Command::new(exe);
    cmd.args(args)
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = cmd.spawn()?;
    let stdout_pipe = child.stdout.take();
    let stderr_pipe = child.stderr.take();

    let (status, stdout_bytes, stderr_bytes, timed_out) = std::thread::scope(|s| {
        let stdout_handle = s.spawn(move || {
            let mut buf = Vec::new();
            if let Some(mut pipe) = stdout_pipe {
                let _ = pipe.read_to_end(&mut buf);
            }
            buf
        });
        let stderr_handle = s.spawn(move || {
            let mut buf = Vec::new();
            if let Some(mut pipe) = stderr_pipe {
                let _ = pipe.read_to_end(&mut buf);
            }
            buf
        });

        let mut exited = None;
        let mut timed_out = false;
        loop {
            match child.try_wait() {
                Ok(Some(st)) => {
                    exited = Some(st);
                    break;
                }
                Ok(None) => {
                    if start.elapsed() >= timeout {
                        let _ = child.kill();
                        let _ = child.wait();
                        timed_out = true;
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(10));
                }
                Err(err) => return Err(GitError::Io(err)),
            }
        }

        let out_bytes = stdout_handle.join().unwrap_or_default();
        let err_bytes = stderr_handle.join().unwrap_or_default();
        Ok((exited, out_bytes, err_bytes, timed_out))
    })?;

    if timed_out {
        return Err(GitError::TimedOut {
            command: format!("{} {}", exe.display(), args.join(" ")),
            timeout_secs: timeout.as_secs(),
        });
    }

    Ok(ToolOutput {
        success: status.is_some_and(|s| s.success()),
        exit_code: status.and_then(|s| s.code()),
        stdout: String::from_utf8_lossy(&stdout_bytes).into_owned(),
        stderr: String::from_utf8_lossy(&stderr_bytes).into_owned(),
    })
}
