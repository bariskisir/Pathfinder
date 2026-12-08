//! Parsing and formatting utilities for SSH remote URLs, OpenSSH error output,
//! SHA-256 public key fingerprints, and `known_hosts` entries.

use sha2::Digest;
use sha2::Sha256;
use std::path::PathBuf;

/// Parsed SSH host and optional explicit port extracted from a Git remote URL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SshUrlTarget {
    pub(crate) host: String,
    pub(crate) port: Option<u16>,
}

/// Diagnostic hints extracted from OpenSSH stderr when host verification fails.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct SshStderrHints {
    pub(crate) changed: bool,
    pub(crate) host: Option<String>,
    pub(crate) port: Option<u16>,
    pub(crate) fingerprint: Option<String>,
    pub(crate) offending_key_type: Option<String>,
    pub(crate) offending_known_hosts: Option<PathBuf>,
    pub(crate) offending_hosts: Vec<String>,
}

/// Result of checking a `known_hosts` file for a host/key pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum KnownHostsMatch {
    /// Host token was not found in plain `known_hosts` entries.
    Missing,
    /// Host token matched and the exact key material is already trusted.
    ExactMatch,
    /// Host token exists with a different key.
    Mismatch,
}

/// Returns `true` when raw Git/SSH stderr indicates an SSH host key verification failure
/// (either an unknown host or a changed host key).
pub fn is_ssh_host_key_stderr(stderr: &str) -> bool {
    let lower = stderr.to_ascii_lowercase();
    lower.contains("host key verification failed")
        || lower.contains("remote host identification has changed")
        || (lower.contains("host key for ") && lower.contains("has changed"))
        || lower.contains("the authenticity of host ")
}

/// Returns `true` when raw Git/SSH stderr explicitly indicates that a previously
/// known SSH server's host key has changed.
pub fn is_ssh_host_key_changed_stderr(stderr: &str) -> bool {
    let lower = stderr.to_ascii_lowercase();
    lower.contains("remote host identification has changed")
        || (lower.contains("host key for ") && lower.contains("has changed"))
        || lower.contains("offending ")
}

/// Extracts an SSH host and optional explicit port from a Git remote URL.
///
/// Supports `ssh://`, `git+ssh://`, SCP-like (`user@host:path`, `alias:path`,
/// `[user@host:port]:path`), and IPv6 literals while rejecting HTTP(S), `file://`,
/// `git://`, and local/Windows drive paths.
pub(crate) fn parse_ssh_url(url: &str) -> Option<SshUrlTarget> {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return None;
    }

    if let Some(rest) = strip_ssh_scheme(trimmed) {
        return parse_ssh_authority(rest);
    }

    // Reject other explicit URI schemes (`https://`, `http://`, `file://`, `git://`, etc.).
    if trimmed.contains("://") {
        return None;
    }

    // Reject obvious local paths (`/...`, `./...`, `../...`, `\...`).
    if trimmed.starts_with('/')
        || trimmed.starts_with('\\')
        || trimmed.starts_with("./")
        || trimmed.starts_with("../")
    {
        return None;
    }

    // Bracketed SCP-like form: `[user@host:2222]:org/repo.git` or `[host]:path`.
    if let Some(after_open) = trimmed.strip_prefix('[') {
        let (inside, after_close) = after_open.split_once(']')?;
        if !after_close.starts_with(':') {
            return None;
        }
        return parse_host_port_with_user(inside);
    }

    // Standard SCP-like form: `[user@]host:path` (no `/` or `\` before `:`).
    let (before_colon, _path) = trimmed.split_once(':')?;
    if before_colon.is_empty() || before_colon.contains('/') || before_colon.contains('\\') {
        return None;
    }
    // Exclude Windows drive-letter paths such as `C:\repo` or `D:/repo`.
    if before_colon.len() == 1 && before_colon.as_bytes()[0].is_ascii_alphabetic() {
        return None;
    }

    let host_part = before_colon
        .rsplit_once('@')
        .map_or(before_colon, |(_, h)| h)
        .trim();
    if !is_valid_ssh_host(host_part) {
        return None;
    }
    Some(SshUrlTarget {
        host: host_part.to_string(),
        port: None,
    })
}

fn strip_ssh_scheme(url: &str) -> Option<&str> {
    let lower = url.to_ascii_lowercase();
    if lower.starts_with("ssh://") {
        Some(&url[6..])
    } else if lower.starts_with("git+ssh://") {
        Some(&url[10..])
    } else {
        None
    }
}

fn parse_ssh_authority(rest: &str) -> Option<SshUrlTarget> {
    let authority = rest.split('/').next().unwrap_or(rest).trim();
    if authority.is_empty() {
        return None;
    }
    parse_host_port_with_user(authority)
}

fn parse_host_port_with_user(authority: &str) -> Option<SshUrlTarget> {
    let host_port = authority
        .rsplit_once('@')
        .map_or(authority, |(_, hp)| hp)
        .trim();
    parse_host_port_token(host_port)
}

/// Parses `host`, `host:port`, `[host]:port`, or `[ipv6]` tokens.
pub(crate) fn parse_host_port_token(token: &str) -> Option<SshUrlTarget> {
    let t = token.trim().trim_matches('\'').trim_matches('"');
    if t.is_empty() {
        return None;
    }
    if let Some(after_open) = t.strip_prefix('[') {
        let (host, rest) = after_open.split_once(']')?;
        let host = host.trim();
        if !is_valid_ssh_host(host) {
            return None;
        }
        let port = if let Some(port_str) = rest.strip_prefix(':') {
            Some(port_str.trim().parse::<u16>().ok()?)
        } else if rest.is_empty() {
            None
        } else {
            return None;
        };
        return Some(SshUrlTarget {
            host: host.to_string(),
            port,
        });
    }

    if let Some((host, port_str)) = t.rsplit_once(':')
        && !host.contains(':')
        && let Ok(port) = port_str.trim().parse::<u16>()
    {
        let host = host.trim();
        if is_valid_ssh_host(host) {
            return Some(SshUrlTarget {
                host: host.to_string(),
                port: Some(port),
            });
        }
        return None;
    }

    if is_valid_ssh_host(t) {
        Some(SshUrlTarget {
            host: t.to_string(),
            port: None,
        })
    } else {
        None
    }
}

/// Validates a host string before passing it as a subprocess argument to SSH tools.
pub(crate) fn is_valid_ssh_host(host: &str) -> bool {
    !host.is_empty()
        && !host.starts_with('-')
        && host
            .bytes()
            .all(|b| !b.is_ascii_whitespace() && !b.is_ascii_control())
}

/// Extracts host, port, fingerprint, and offending `known_hosts` clues from OpenSSH stderr.
pub(crate) fn parse_ssh_stderr_hints(stderr: &str) -> SshStderrHints {
    let mut hints = SshStderrHints {
        changed: is_ssh_host_key_changed_stderr(stderr),
        ..Default::default()
    };

    for raw_line in stderr.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }

        // `Host key for [example.com]:2222 has changed ...`
        if let Some(rest) = line.strip_prefix("Host key for ")
            && let Some((host_tok, _)) = rest.split_once(" has changed")
        {
            let trimmed_tok = host_tok.trim();
            if !trimmed_tok.is_empty() {
                push_unique(&mut hints.offending_hosts, trimmed_tok.to_string());
                if hints.host.is_none()
                    && let Some(parsed) = parse_host_port_token(trimmed_tok)
                {
                    hints.host = Some(parsed.host);
                    hints.port = parsed.port;
                }
            }
        }

        // `The authenticity of host 'github.com (140.82.121.3)' can't be established.`
        if let Some(rest) = line.strip_prefix("The authenticity of host '")
            && let Some((inside, _)) = rest.split_once('\'')
        {
            let host_tok = inside.split_whitespace().next().unwrap_or("");
            if hints.host.is_none()
                && let Some(parsed) = parse_host_port_token(host_tok)
            {
                hints.host = Some(parsed.host);
                hints.port = parsed.port;
            }
        }

        // `Offending ED25519 key in C:\Users\user/.ssh/known_hosts:3`
        // `Offending key for IP in /home/user/.ssh/known_hosts:5`
        if let Some(rest) = line.strip_prefix("Offending ")
            && let Some((kind_part, path_part)) = rest.split_once(" in ")
        {
            if hints.offending_key_type.is_none()
                && let Some(key_word) = kind_part.strip_suffix(" key")
                && !key_word.eq_ignore_ascii_case("key for ip")
            {
                let kw = key_word.trim();
                if !kw.is_empty() && !kw.contains(' ') {
                    hints.offending_key_type = Some(kw.to_string());
                }
            }
            if hints.offending_known_hosts.is_none()
                && let Some(path_str) = strip_trailing_line_number(path_part.trim())
            {
                hints.offending_known_hosts = Some(normalize_ssh_path(path_str));
            }
        }

        // `SHA256:...` fingerprint line or inline fingerprint
        if hints.fingerprint.is_none()
            && let Some(idx) = line.find("SHA256:")
        {
            let fp_raw = line[idx..]
                .split_whitespace()
                .next()
                .unwrap_or("")
                .trim_end_matches('.');
            if fp_raw.len() > "SHA256:".len() {
                hints.fingerprint = Some(normalize_fingerprint(fp_raw));
            }
        }
    }

    hints
}

fn push_unique(list: &mut Vec<String>, item: String) {
    if !list.iter().any(|existing| existing == &item) {
        list.push(item);
    }
}

fn strip_trailing_line_number(s: &str) -> Option<&str> {
    let (path, line_num) = s.rsplit_once(':')?;
    if !path.is_empty() && line_num.chars().all(|c| c.is_ascii_digit()) {
        Some(path)
    } else {
        Some(s)
    }
}

/// Normalizes fingerprint strings by stripping optional base64 `=` padding for comparison.
pub(crate) fn normalize_fingerprint(fp: &str) -> String {
    fp.trim()
        .trim_end_matches('.')
        .trim_end_matches('=')
        .to_string()
}

/// Formats the canonical host token stored in OpenSSH `known_hosts` files.
pub(crate) fn known_hosts_host_token(host: &str, port: u16) -> String {
    let lower = host.trim().to_ascii_lowercase();
    if port == 22 {
        lower
    } else {
        format!("[{lower}]:{port}")
    }
}

/// Converts an OpenSSH key algorithm name into a concise human-readable display label.
pub(crate) fn friendly_key_type(ssh_key_type: &str) -> String {
    match ssh_key_type {
        "ssh-ed25519" | "sk-ssh-ed25519@openssh.com" => "Ed25519".to_string(),
        "ecdsa-sha2-nistp256"
        | "ecdsa-sha2-nistp384"
        | "ecdsa-sha2-nistp521"
        | "sk-ecdsa-sha2-nistp256@openssh.com" => "ECDSA".to_string(),
        "ssh-rsa" | "rsa-sha2-256" | "rsa-sha2-512" => "RSA".to_string(),
        "ssh-dss" => "DSA".to_string(),
        other => other.to_string(),
    }
}

/// Returns `true` when an OpenSSH key type matches a short offending key name from stderr
/// (such as `ED25519`, `ECDSA`, `RSA`, `DSA`).
pub(crate) fn key_type_matches_label(ssh_key_type: &str, label: &str) -> bool {
    let l = label.trim().to_ascii_lowercase();
    if ssh_key_type.eq_ignore_ascii_case(&l) {
        return true;
    }
    friendly_key_type(ssh_key_type).eq_ignore_ascii_case(&l)
}

/// Computes the OpenSSH `SHA256:<base64>` fingerprint directly from a base64 public key blob.
pub(crate) fn compute_sha256_fingerprint(key_base64: &str) -> Option<String> {
    let raw = decode_base64(key_base64)?;
    let digest = Sha256::digest(&raw);
    Some(format!("SHA256:{}", encode_base64_no_pad(&digest)))
}

/// Inspects plain (non-hashed) lines of a `known_hosts` file for `host_token`.
pub(crate) fn check_known_hosts_content(
    content: &str,
    host_token: &str,
    key_type: &str,
    key_base64: &str,
) -> KnownHostsMatch {
    let target = host_token.trim().to_ascii_lowercase();
    let mut saw_host = false;

    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with('@') {
            continue;
        }
        let mut parts = line.split_whitespace();
        let Some(hosts_field) = parts.next() else {
            continue;
        };
        let Some(entry_key_type) = parts.next() else {
            continue;
        };
        let Some(entry_key_b64) = parts.next() else {
            continue;
        };
        if hosts_field.starts_with("|1|") {
            continue;
        }
        if host_field_matches(hosts_field, &target) {
            saw_host = true;
            if entry_key_type == key_type && entry_key_b64 == key_base64 {
                return KnownHostsMatch::ExactMatch;
            }
        }
    }

    if saw_host {
        KnownHostsMatch::Mismatch
    } else {
        KnownHostsMatch::Missing
    }
}

/// Removes plain (non-hashed) entries matching any of `host_tokens` from `known_hosts` content.
///
/// Comma-separated host lists have only the matched token stripped so unrelated hosts on
/// the same line are preserved.
pub(crate) fn remove_plain_known_hosts_entries(content: &str, host_tokens: &[String]) -> String {
    let targets: Vec<String> = host_tokens
        .iter()
        .map(|h| h.trim().to_ascii_lowercase())
        .filter(|h| !h.is_empty())
        .collect();
    if targets.is_empty() {
        return content.to_string();
    }

    let mut out_lines: Vec<String> = Vec::new();
    for raw_line in content.lines() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty()
            || trimmed.starts_with('#')
            || trimmed.starts_with('@')
            || trimmed.starts_with("|1|")
        {
            out_lines.push(raw_line.to_string());
            continue;
        }
        let Some((hosts_field, rest)) = split_first_whitespace(trimmed) else {
            out_lines.push(raw_line.to_string());
            continue;
        };
        let remaining: Vec<&str> = hosts_field
            .split(',')
            .filter(|tok| !targets.iter().any(|t| tok.trim().eq_ignore_ascii_case(t)))
            .collect();
        if remaining.is_empty() {
            continue;
        }
        if remaining.len() == hosts_field.split(',').count() {
            out_lines.push(raw_line.to_string());
        } else {
            out_lines.push(format!("{} {}", remaining.join(","), rest.trim_start()));
        }
    }

    if out_lines.is_empty() {
        String::new()
    } else {
        format!("{}\n", out_lines.join("\n"))
    }
}

fn split_first_whitespace(s: &str) -> Option<(&str, &str)> {
    let idx = s.find(char::is_whitespace)?;
    Some((&s[..idx], &s[idx..]))
}

fn host_field_matches(hosts_field: &str, target_lower: &str) -> bool {
    hosts_field
        .split(',')
        .any(|tok| tok.trim().eq_ignore_ascii_case(target_lower))
}

/// Normalizes an SSH path returned by `ssh -G` or OpenSSH stderr (`~`, `%d`, and Windows MSYS2 `/c/...`).
pub(crate) fn normalize_ssh_path(raw: &str) -> PathBuf {
    let trimmed = raw.trim().trim_matches('"').trim_matches('\'');
    let home = resolve_user_home();

    if let Some(home_dir) = &home {
        if let Some(rest) = trimmed
            .strip_prefix("~/")
            .or_else(|| trimmed.strip_prefix("~\\"))
        {
            return home_dir.join(rest);
        }
        if let Some(rest) = trimmed
            .strip_prefix("%d/")
            .or_else(|| trimmed.strip_prefix("%d\\"))
        {
            return home_dir.join(rest);
        }
        if trimmed == "~" || trimmed == "%d" {
            return home_dir.clone();
        }
    }

    #[cfg(target_os = "windows")]
    if let Some(converted) = convert_msys_drive_path(trimmed) {
        return converted;
    }

    PathBuf::from(trimmed)
}

/// Resolves the user's home directory consistently with OpenSSH (`HOME` / `USERPROFILE`).
pub(crate) fn resolve_user_home() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("USERPROFILE")
            .or_else(|| std::env::var_os("HOME"))
            .map(PathBuf::from)
    }
    #[cfg(not(target_os = "windows"))]
    {
        std::env::var_os("HOME").map(PathBuf::from)
    }
}

/// Converts Git-for-Windows MSYS2 paths (`/c/Users/...`) to native Windows paths (`C:\Users\...`).
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub(crate) fn convert_msys_drive_path(raw: &str) -> Option<PathBuf> {
    let bytes = raw.as_bytes();
    if bytes.len() >= 3 && bytes[0] == b'/' && bytes[1].is_ascii_alphabetic() && bytes[2] == b'/' {
        let drive = (bytes[1] as char).to_ascii_uppercase();
        let rest = raw[3..].replace('/', "\\");
        return Some(PathBuf::from(format!("{drive}:\\{rest}")));
    }
    None
}

fn decode_base64(input: &str) -> Option<Vec<u8>> {
    let clean: Vec<u8> = input.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    if clean.is_empty() || !clean.len().is_multiple_of(4) {
        return None;
    }
    let mut out = Vec::with_capacity((clean.len() / 4) * 3);
    for chunk in clean.as_chunks::<4>().0 {
        let a = b64_val(chunk[0])?;
        let b = b64_val(chunk[1])?;
        out.push((a << 2) | (b >> 4));
        if chunk[2] != b'=' {
            let c = b64_val(chunk[2])?;
            out.push((b << 4) | (c >> 2));
            if chunk[3] != b'=' {
                let d = b64_val(chunk[3])?;
                out.push((c << 6) | d);
            }
        } else if chunk[3] != b'=' {
            return None;
        }
    }
    Some(out)
}

fn b64_val(b: u8) -> Option<u8> {
    match b {
        b'A'..=b'Z' => Some(b - b'A'),
        b'a'..=b'z' => Some(b - b'a' + 26),
        b'0'..=b'9' => Some(b - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    }
}

fn encode_base64_no_pad(data: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b0 = u32::from(chunk[0]);
        let b1 = chunk.get(1).copied().map_or(0, u32::from);
        let b2 = chunk.get(2).copied().map_or(0, u32::from);
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((triple >> 18) & 0x3F) as usize] as char);
        out.push(TABLE[((triple >> 12) & 0x3F) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((triple >> 6) & 0x3F) as usize] as char);
        }
        if chunk.len() > 2 {
            out.push(TABLE[(triple & 0x3F) as usize] as char);
        }
    }
    out
}
