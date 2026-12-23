use sha2::Digest;
use sha2::Sha256;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SshUrlTarget {
    pub(crate) host: String,
    pub(crate) port: Option<u16>,
}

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum KnownHostsMatch {
    Missing,

    ExactMatch,

    Mismatch,
}

pub fn is_ssh_host_key_stderr(stderr: &str) -> bool {
    let lower = stderr.to_ascii_lowercase();
    lower.contains("host key verification failed")
        || lower.contains("remote host identification has changed")
        || (lower.contains("host key for ") && lower.contains("has changed"))
        || lower.contains("the authenticity of host ")
}

pub fn is_ssh_host_key_changed_stderr(stderr: &str) -> bool {
    let lower = stderr.to_ascii_lowercase();
    lower.contains("remote host identification has changed")
        || (lower.contains("host key for ") && lower.contains("has changed"))
        || lower.contains("offending ")
}

pub(crate) fn parse_ssh_url(url: &str) -> Option<SshUrlTarget> {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return None;
    }

    if let Some(rest) = strip_ssh_scheme(trimmed) {
        return parse_ssh_authority(rest);
    }

    if trimmed.contains("://") {
        return None;
    }

    if trimmed.starts_with('/')
        || trimmed.starts_with('\\')
        || trimmed.starts_with("./")
        || trimmed.starts_with("../")
    {
        return None;
    }

    if let Some(after_open) = trimmed.strip_prefix('[') {
        let (inside, after_close) = after_open.split_once(']')?;
        if !after_close.starts_with(':') {
            return None;
        }
        return parse_host_port_with_user(inside);
    }

    let (before_colon, _path) = trimmed.split_once(':')?;
    if before_colon.is_empty() || before_colon.contains('/') || before_colon.contains('\\') {
        return None;
    }

    if before_colon.len() == 1 && before_colon.as_bytes()[0].is_ascii_alphabetic() {
        return None;
    }

    let host_part = before_colon.rsplit_once('@').map_or(before_colon, |(_, h)| h).trim();
    if !is_valid_ssh_host(host_part) {
        return None;
    }
    Some(SshUrlTarget { host: host_part.to_string(), port: None })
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
    let host_port = authority.rsplit_once('@').map_or(authority, |(_, hp)| hp).trim();
    parse_host_port_token(host_port)
}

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
        return Some(SshUrlTarget { host: host.to_string(), port });
    }

    if let Some((host, port_str)) = t.rsplit_once(':')
        && !host.contains(':')
        && let Ok(port) = port_str.trim().parse::<u16>()
    {
        let host = host.trim();
        if is_valid_ssh_host(host) {
            return Some(SshUrlTarget { host: host.to_string(), port: Some(port) });
        }
        return None;
    }

    if is_valid_ssh_host(t) { Some(SshUrlTarget { host: t.to_string(), port: None }) } else { None }
}

pub(crate) fn is_valid_ssh_host(host: &str) -> bool {
    !host.is_empty()
        && !host.starts_with('-')
        && host.bytes().all(|b| !b.is_ascii_whitespace() && !b.is_ascii_control())
}

pub(crate) fn parse_ssh_stderr_hints(stderr: &str) -> SshStderrHints {
    let mut hints = SshStderrHints { changed: is_ssh_host_key_changed_stderr(stderr), ..Default::default() };

    for raw_line in stderr.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }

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

        if hints.fingerprint.is_none()
            && let Some(idx) = line.find("SHA256:")
        {
            let fp_raw = line[idx..].split_whitespace().next().unwrap_or("").trim_end_matches('.');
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
    if !path.is_empty() && line_num.chars().all(|c| c.is_ascii_digit()) { Some(path) } else { Some(s) }
}

pub(crate) fn normalize_fingerprint(fp: &str) -> String {
    fp.trim().trim_end_matches('.').trim_end_matches('=').to_string()
}

#[path = "known_hosts.rs"]
mod known_hosts;
pub(crate) use known_hosts::check_known_hosts_content;
pub(crate) use known_hosts::compute_sha256_fingerprint;
#[cfg(test)]
pub(crate) use known_hosts::convert_msys_drive_path;
pub(crate) use known_hosts::friendly_key_type;
pub(crate) use known_hosts::key_type_matches_label;
pub(crate) use known_hosts::known_hosts_host_token;
pub(crate) use known_hosts::normalize_ssh_path;
pub(crate) use known_hosts::remove_plain_known_hosts_entries;
pub(crate) use known_hosts::resolve_user_home;
