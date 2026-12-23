use super::*;

pub(super) fn scan_host_keys(
    runner: &SystemGitRunner,
    connect_host: &str,
    port: u16,
) -> GitResult<Vec<ScannedHostKey>> {
    if !is_valid_ssh_host(connect_host) {
        return Err(GitError::InvalidInput(format!("invalid SSH hostname `{connect_host}`")));
    }
    let keyscan_exe = find_ssh_tool(runner, "ssh-keyscan").ok_or_else(|| {
        GitError::InvalidInput("ssh-keyscan executable not found in Git installation or PATH".into())
    })?;
    let port_str = port.to_string();
    let out = run_tool_bounded(
        &keyscan_exe,
        &["-T", SSH_KEYSCAN_CONNECT_SECS, "-p", &port_str, connect_host],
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

    if let Some(hint_fp) = &hints.fingerprint {
        let norm_hint = normalize_fingerprint(hint_fp);
        if let Some(found) = keys.iter().find(|k| normalize_fingerprint(&k.fingerprint) == norm_hint) {
            return Some(found);
        }
    }

    if let Some(offending_kind) = &hints.offending_key_type
        && let Some(found) = keys.iter().find(|k| key_type_matches_label(&k.key_type, offending_kind))
    {
        return Some(found);
    }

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

    for alg in DEFAULT_KEY_PREFERENCE {
        if let Some(found) = keys.iter().find(|k| k.key_type == *alg) {
            return Some(found);
        }
    }

    keys.first()
}

pub(super) fn detect_known_hosts_status(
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
                if content.contains("|1|")
                    && has_mismatched_hashed_entry(runner, known_hosts_path, host_token, key_type, key_base64)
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
    let Ok(out) = run_tool_bounded(&keygen, &["-F", host_token, "-f", kh_str.as_str()], SSH_KEYGEN_TIMEOUT) else {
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
