mod config;
mod provider;
pub use config::read_primary_remote_url;
pub use provider::HostingProvider;
use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParsedRemoteUrl {
    pub provider: HostingProvider,
    pub host: String,
    pub owner: Option<String>,
    pub repo: Option<String>,
    pub clone_url: String,
    pub web_url: Option<String>,
}

impl ParsedRemoteUrl {
    pub fn commit_url(&self, hash: &str) -> Option<String> {
        if !matches!(hash.len(), 40 | 64) || !hash.bytes().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        let base = self.web_url.as_deref()?.split(['?', '#']).next()?;
        if self.host.contains('@') || base.contains(['\\', '\n', '\r']) {
            return None;
        }
        let route = match self.provider {
            HostingProvider::GitLab => "-/commit",
            HostingProvider::Bitbucket => "commits",
            HostingProvider::Generic => return None,
            HostingProvider::AzureDevOps
                if self.host == "ssh.dev.azure.com" || self.host == "vs-ssh.visualstudio.com" =>
            {
                let mut parts = base.split_once("/v3/")?.1.split('/');
                let (org, project, repo) = (parts.next()?, parts.next()?, parts.next()?);
                if parts.next().is_some() {
                    return None;
                }
                return Some(format!("https://dev.azure.com/{org}/{project}/_git/{repo}/commit/{hash}"));
            }
            _ => "commit",
        };
        Some(format!("{base}/{route}/{hash}"))
    }
}

fn strip_git_suffix(segment: &str) -> &str {
    segment.strip_suffix(".git").unwrap_or(segment)
}

fn parse_scheme_url(raw: &str) -> Option<(String, String, String)> {
    let (scheme, rest) = raw.split_once("://")?;
    let scheme_lower = scheme.to_ascii_lowercase();
    if !matches!(scheme_lower.as_str(), "https" | "http" | "ssh" | "git") {
        return None;
    }
    let (authority, path_raw) = rest.split_once('/').unwrap_or((rest, ""));
    let host_port = authority.rsplit_once('@').map_or(authority, |(_, right)| right);
    let host = if matches!(scheme_lower.as_str(), "http" | "https") {
        host_port
    } else if let Some((name, port)) = host_port.rsplit_once(':')
        && port.parse::<u16>().is_ok()
    {
        name
    } else {
        host_port
    }
    .trim()
    .to_ascii_lowercase();
    if host.is_empty() || host.chars().any(char::is_whitespace) {
        return None;
    }
    let clean_path = path_raw.split(['?', '#']).next().unwrap_or("").trim_matches('/').to_string();
    Some((scheme_lower, host, clean_path))
}

fn parse_scp_url(raw: &str) -> Option<(String, String)> {
    if raw.contains("://") || raw.contains('\\') {
        return None;
    }
    let (user_host, path_raw) = raw.split_once(':')?;
    let (user, host) = user_host.rsplit_once('@')?;
    if user.is_empty()
        || user.chars().any(char::is_whitespace)
        || host.is_empty()
        || host.chars().any(|c| c.is_whitespace() || c == '/')
        || path_raw.is_empty()
        || path_raw.chars().any(char::is_whitespace)
    {
        return None;
    }
    let clean_path = path_raw.trim_matches('/').to_string();
    Some((host.to_ascii_lowercase(), clean_path))
}

fn extract_owner_repo(path_no_git: &str) -> (Option<String>, Option<String>) {
    let parts: Vec<&str> = path_no_git.split('/').filter(|segment| !segment.is_empty()).collect();
    match parts.as_slice() {
        [] => (None, None),
        [single] => (None, Some((*single).to_string())),
        [head @ .., last] => (Some(head.join("/")), Some((*last).to_string())),
    }
}

pub fn parse_remote_url(raw: &str) -> Option<ParsedRemoteUrl> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }

    if let Some((scheme, host, path)) = parse_scheme_url(trimmed) {
        let provider = HostingProvider::from_host(&host);
        let path_no_git = strip_git_suffix(&path).trim_matches('/');
        let (owner, repo) = extract_owner_repo(path_no_git);
        let web_url = if path_no_git.is_empty() {
            None
        } else {
            let web_scheme = if scheme == "http" { "http" } else { "https" };
            Some(format!("{web_scheme}://{host}/{path_no_git}"))
        };
        return Some(ParsedRemoteUrl { provider, host, owner, repo, clone_url: trimmed.to_string(), web_url });
    }

    if let Some((host, path)) = parse_scp_url(trimmed) {
        let provider = HostingProvider::from_host(&host);
        let path_no_git = strip_git_suffix(&path).trim_matches('/');
        let (owner, repo) = extract_owner_repo(path_no_git);
        let web_url = if path_no_git.is_empty() { None } else { Some(format!("https://{host}/{path_no_git}")) };
        return Some(ParsedRemoteUrl { provider, host, owner, repo, clone_url: trimmed.to_string(), web_url });
    }

    None
}

pub fn resolve_clone_source(input: &str, preferred_provider: HostingProvider) -> Option<ParsedRemoteUrl> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(parsed) = parse_remote_url(trimmed) {
        return Some(parsed);
    }

    let candidate = trimmed.trim_matches('/');
    if candidate.contains(char::is_whitespace) || candidate.contains('\\') || candidate.contains(':') {
        return None;
    }
    let host = preferred_provider.default_host()?;
    let parts: Vec<&str> = candidate.split('/').map(strip_git_suffix).filter(|s| !s.is_empty()).collect();
    if parts.len() < 2 {
        return None;
    }
    let path_no_git = parts.join("/");
    let (owner, repo) = extract_owner_repo(&path_no_git);
    let clone_url = format!("https://{host}/{path_no_git}.git");
    let web_url = Some(format!("https://{host}/{path_no_git}"));
    Some(ParsedRemoteUrl { provider: preferred_provider, host: host.to_string(), owner, repo, clone_url, web_url })
}

pub fn extract_clone_url_from_text(text: &str) -> Option<String> {
    for token in text.split_whitespace() {
        let candidate =
            token.trim_matches(|c: char| matches!(c, '"' | '\'' | '<' | '>' | '(' | ')' | '[' | ']' | ',' | ';'));
        if parse_remote_url(candidate).is_some() {
            return Some(candidate.to_string());
        }
    }
    None
}
