use super::*;

pub(super) fn resolve_target_from_lookup(
    target: &SshLookupTarget,
    hints: &SshStderrHints,
) -> Option<SshUrlTarget> {
    match target {
        SshLookupTarget::Url(url) => parse_ssh_url(url)
            .or_else(|| hints.host.as_ref().map(|h| SshUrlTarget { host: h.clone(), port: hints.port })),
        SshLookupTarget::Repo { repo, remote, prefer_push_url } => {
            resolve_repo_ssh_target(repo, remote.as_deref(), *prefer_push_url, hints)
        }
    }
}

fn pick_remote_url(r: &crate::git::repo::RemoteInfo, prefer_push_url: bool) -> &str {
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

    if let Some(hint_host) = &hints.host {
        for r in &remotes {
            if let Some(parsed) = parse_ssh_url(pick_remote_url(r, prefer_push_url))
                && parsed.host.eq_ignore_ascii_case(hint_host)
            {
                return Some(parsed);
            }
        }
    }

    if let Ok(Some(branch_name)) = current_branch_name(repo)
        && let Ok(Some(branch_remote)) = repo.config_get(&format!("branch.{branch_name}.remote"))
        && let Some(found) = remotes.iter().find(|r| r.name == branch_remote.trim())
        && let Some(parsed) = parse_ssh_url(pick_remote_url(found, prefer_push_url))
    {
        return Some(parsed);
    }

    if let Some(origin) = remotes.iter().find(|r| r.name == "origin")
        && let Some(parsed) = parse_ssh_url(pick_remote_url(origin, prefer_push_url))
    {
        return Some(parsed);
    }

    for r in &remotes {
        if let Some(parsed) = parse_ssh_url(pick_remote_url(r, prefer_push_url)) {
            return Some(parsed);
        }
    }

    if let Some(sub_target) = parse_first_ssh_submodule_url(repo, hints.host.as_deref()) {
        return Some(sub_target);
    }

    hints.host.as_ref().map(|h| SshUrlTarget { host: h.clone(), port: hints.port })
}

fn current_branch_name(repo: &GitRepository) -> GitResult<Option<String>> {
    let out = repo.runner().run_raw(
        &crate::git::runner::GitCommandSpec::new(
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

fn parse_first_ssh_submodule_url(repo: &GitRepository, hint_host: Option<&str>) -> Option<SshUrlTarget> {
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
