use super::*;

pub(crate) fn ctx_mod_key() -> &'static str {
    if cfg!(target_os = "macos") { "⌘" } else { "Ctrl" }
}

pub(crate) fn resolve_local_branch_remote(app: &PathFinderApp, branch: &str) -> (String, String) {
    if let Some(tab) = app.active_tab()
        && let Some(up) =
            tab.branches.iter().find(|b| !b.is_remote && b.name == branch).and_then(|b| b.upstream.as_deref())
        && let Some((rem, br)) = up.split_once('/')
    {
        return (rem.to_string(), br.to_string());
    }
    let fallback = app
        .active_tab()
        .and_then(|tab| {
            tab.remotes.iter().find(|r| r.name == "origin").or_else(|| tab.remotes.first()).map(|r| r.name.clone())
        })
        .unwrap_or_else(|| "origin".to_string());
    (fallback, branch.to_string())
}

pub(crate) fn build_branch_web_link(app: &PathFinderApp, ref_name: &str, is_remote: bool) -> String {
    let (remote_name, short_branch) = if is_remote {
        ref_name
            .split_once('/')
            .map_or(("origin".to_string(), ref_name.to_string()), |(r, b)| (r.to_string(), b.to_string()))
    } else {
        resolve_local_branch_remote(app, ref_name)
    };
    let fetch_url = app
        .active_tab()
        .and_then(|tab| {
            tab.remotes
                .iter()
                .find(|r| r.name == remote_name)
                .or_else(|| tab.remotes.first())
                .map(|r| r.fetch_url.clone())
        })
        .unwrap_or_default();
    if let Some(parsed) = parse_remote_url(&fetch_url)
        && let Some(base) = parsed.web_url
    {
        return match parsed.provider {
            HostingProvider::GitLab => format!("{base}/-/tree/{short_branch}"),
            HostingProvider::Bitbucket => format!("{base}/src/{short_branch}"),
            HostingProvider::AzureDevOps => format!("{base}?version=GB{short_branch}"),
            _ => format!("{base}/tree/{short_branch}"),
        };
    }
    if !fetch_url.is_empty() { fetch_url } else { ref_name.to_string() }
}
