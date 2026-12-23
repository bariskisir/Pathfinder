use super::*;

pub(super) fn extract_ssh_command_overrides(repo: Option<&GitRepository>) -> SshCommandOverrides {
    let cmd_str = std::env::var("GIT_SSH_COMMAND").ok().filter(|s| !s.trim().is_empty()).or_else(|| {
        repo.and_then(|r| r.config_get("core.sshCommand").ok().flatten()).filter(|s| !s.trim().is_empty())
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

pub(super) fn resolve_ssh_config(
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
                if let Some(first) = val.split_whitespace().find(|p| !p.eq_ignore_ascii_case("none")) {
                    cfg.known_hosts_path = Some(normalize_ssh_path(first));
                }
            }
            "hostkeyalgorithms" => {
                cfg.host_key_algorithms =
                    val.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
            }
            _ => {}
        }
    }
    cfg
}
