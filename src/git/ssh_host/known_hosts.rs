use super::*;

pub(crate) fn known_hosts_host_token(host: &str, port: u16) -> String {
    let lower = host.trim().to_ascii_lowercase();
    if port == 22 { lower } else { format!("[{lower}]:{port}") }
}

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

pub(crate) fn key_type_matches_label(ssh_key_type: &str, label: &str) -> bool {
    let l = label.trim().to_ascii_lowercase();
    if ssh_key_type.eq_ignore_ascii_case(&l) {
        return true;
    }
    friendly_key_type(ssh_key_type).eq_ignore_ascii_case(&l)
}

pub(crate) fn compute_sha256_fingerprint(key_base64: &str) -> Option<String> {
    let raw = decode_base64(key_base64)?;
    let digest = Sha256::digest(&raw);
    Some(format!("SHA256:{}", encode_base64_no_pad(&digest)))
}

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

    if saw_host { KnownHostsMatch::Mismatch } else { KnownHostsMatch::Missing }
}

pub(crate) fn remove_plain_known_hosts_entries(content: &str, host_tokens: &[String]) -> String {
    let targets: Vec<String> =
        host_tokens.iter().map(|h| h.trim().to_ascii_lowercase()).filter(|h| !h.is_empty()).collect();
    if targets.is_empty() {
        return content.to_string();
    }

    let mut out_lines: Vec<String> = Vec::new();
    for raw_line in content.lines() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with('@') || trimmed.starts_with("|1|")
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

    if out_lines.is_empty() { String::new() } else { format!("{}\n", out_lines.join("\n")) }
}

fn split_first_whitespace(s: &str) -> Option<(&str, &str)> {
    let idx = s.find(char::is_whitespace)?;
    Some((&s[..idx], &s[idx..]))
}

fn host_field_matches(hosts_field: &str, target_lower: &str) -> bool {
    hosts_field.split(',').any(|tok| tok.trim().eq_ignore_ascii_case(target_lower))
}

pub(crate) fn normalize_ssh_path(raw: &str) -> PathBuf {
    let trimmed = raw.trim().trim_matches('"').trim_matches('\'');
    let home = resolve_user_home();

    if let Some(home_dir) = &home {
        if let Some(rest) = trimmed.strip_prefix("~/").or_else(|| trimmed.strip_prefix("~\\")) {
            return home_dir.join(rest);
        }
        if let Some(rest) = trimmed.strip_prefix("%d/").or_else(|| trimmed.strip_prefix("%d\\")) {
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

pub(crate) fn resolve_user_home() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(PathBuf::from)
    }
    #[cfg(not(target_os = "windows"))]
    {
        std::env::var_os("HOME").map(PathBuf::from)
    }
}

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
