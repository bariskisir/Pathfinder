//! Git hosting provider detection, remote URL normalization, and clone source resolution.

use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::Read as _;
use std::path::{Path, PathBuf};

/// Known Git hosting platforms plus a generic remote fallback.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum HostingProvider {
    GitHub,
    GitLab,
    Bitbucket,
    AzureDevOps,
    Codeberg,
    Gitea,
    Forgejo,
    SourceHut,
    #[default]
    Generic,
}

impl HostingProvider {
    /// Ordered list of all hosting providers for picker UIs.
    pub const ALL: [HostingProvider; 9] = [
        HostingProvider::GitHub,
        HostingProvider::GitLab,
        HostingProvider::Bitbucket,
        HostingProvider::AzureDevOps,
        HostingProvider::Codeberg,
        HostingProvider::Gitea,
        HostingProvider::Forgejo,
        HostingProvider::SourceHut,
        HostingProvider::Generic,
    ];

    /// Human-readable platform display name.
    pub fn label(self) -> &'static str {
        match self {
            HostingProvider::GitHub => "GitHub",
            HostingProvider::GitLab => "GitLab",
            HostingProvider::Bitbucket => "Bitbucket",
            HostingProvider::AzureDevOps => "Azure DevOps",
            HostingProvider::Codeberg => "Codeberg",
            HostingProvider::Gitea => "Gitea",
            HostingProvider::Forgejo => "Forgejo",
            HostingProvider::SourceHut => "SourceHut",
            HostingProvider::Generic => "Git / Custom URL",
        }
    }

    /// Canonical default SaaS host when resolving `owner/repo` shorthands.
    pub fn default_host(self) -> Option<&'static str> {
        match self {
            HostingProvider::GitHub => Some("github.com"),
            HostingProvider::GitLab => Some("gitlab.com"),
            HostingProvider::Bitbucket => Some("bitbucket.org"),
            HostingProvider::AzureDevOps => Some("dev.azure.com"),
            HostingProvider::Codeberg => Some("codeberg.org"),
            HostingProvider::Gitea => Some("gitea.com"),
            HostingProvider::Forgejo => Some("next.forgejo.org"),
            HostingProvider::SourceHut => Some("git.sr.ht"),
            HostingProvider::Generic => None,
        }
    }

    /// Detects the most likely hosting provider from a hostname.
    pub fn from_host(host: &str) -> Self {
        let lower = host.trim().to_ascii_lowercase();
        let host_only = lower
            .split(':')
            .next()
            .unwrap_or(&lower)
            .trim_end_matches('.');
        if host_only == "github.com"
            || host_only.ends_with(".github.com")
            || host_only.contains("github")
        {
            HostingProvider::GitHub
        } else if host_only == "gitlab.com"
            || host_only.ends_with(".gitlab.com")
            || host_only.contains("gitlab")
        {
            HostingProvider::GitLab
        } else if host_only == "bitbucket.org" || host_only.contains("bitbucket") {
            HostingProvider::Bitbucket
        } else if host_only == "dev.azure.com"
            || host_only.ends_with(".visualstudio.com")
            || host_only == "vs-ssh.visualstudio.com"
        {
            HostingProvider::AzureDevOps
        } else if host_only == "codeberg.org" {
            HostingProvider::Codeberg
        } else if host_only.contains("forgejo") {
            HostingProvider::Forgejo
        } else if host_only == "gitea.com" || host_only.contains("gitea") {
            HostingProvider::Gitea
        } else if host_only == "git.sr.ht" || host_only.ends_with(".sr.ht") {
            HostingProvider::SourceHut
        } else {
            HostingProvider::Generic
        }
    }
}

/// Normalized host, namespace/repo metadata, clone URL, and secret-free browser URL.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParsedRemoteUrl {
    pub provider: HostingProvider,
    pub host: String,
    pub owner: Option<String>,
    pub repo: Option<String>,
    pub clone_url: String,
    pub web_url: Option<String>,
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
    let host_port = authority
        .rsplit_once('@')
        .map_or(authority, |(_, right)| right);
    let host = host_port
        .split(':')
        .next()
        .unwrap_or(host_port)
        .trim()
        .to_ascii_lowercase();
    if host.is_empty() || host.chars().any(char::is_whitespace) {
        return None;
    }
    let clean_path = path_raw
        .split(['?', '#'])
        .next()
        .unwrap_or("")
        .trim_matches('/')
        .to_string();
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
    let parts: Vec<&str> = path_no_git
        .split('/')
        .filter(|segment| !segment.is_empty())
        .collect();
    match parts.as_slice() {
        [] => (None, None),
        [single] => (None, Some((*single).to_string())),
        [head @ .., last] => (Some(head.join("/")), Some((*last).to_string())),
    }
}

/// Parses an HTTPS, SSH, `git://`, or SCP-style remote URL into normalized components.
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
        return Some(ParsedRemoteUrl {
            provider,
            host,
            owner,
            repo,
            clone_url: trimmed.to_string(),
            web_url,
        });
    }

    if let Some((host, path)) = parse_scp_url(trimmed) {
        let provider = HostingProvider::from_host(&host);
        let path_no_git = strip_git_suffix(&path).trim_matches('/');
        let (owner, repo) = extract_owner_repo(path_no_git);
        let web_url = if path_no_git.is_empty() {
            None
        } else {
            Some(format!("https://{host}/{path_no_git}"))
        };
        return Some(ParsedRemoteUrl {
            provider,
            host,
            owner,
            repo,
            clone_url: trimmed.to_string(),
            web_url,
        });
    }

    None
}

/// Resolves either a full clone URL or an `owner/repo` shorthand into a normalized clone URL.
pub fn resolve_clone_source(
    input: &str,
    preferred_provider: HostingProvider,
) -> Option<ParsedRemoteUrl> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(parsed) = parse_remote_url(trimmed) {
        return Some(parsed);
    }

    // Expand `owner/repo` (or GitLab nested group `org/sub/repo`, SourceHut `~user/repo`)
    // using the selected hosting provider.
    let candidate = trimmed.trim_matches('/');
    if candidate.contains(char::is_whitespace)
        || candidate.contains('\\')
        || candidate.contains(':')
    {
        return None;
    }
    let host = preferred_provider.default_host()?;
    let parts: Vec<&str> = candidate
        .split('/')
        .map(strip_git_suffix)
        .filter(|s| !s.is_empty())
        .collect();
    if parts.len() < 2 {
        return None;
    }
    let path_no_git = parts.join("/");
    let (owner, repo) = extract_owner_repo(&path_no_git);
    let clone_url = format!("https://{host}/{path_no_git}.git");
    let web_url = Some(format!("https://{host}/{path_no_git}"));
    Some(ParsedRemoteUrl {
        provider: preferred_provider,
        host: host.to_string(),
        owner,
        repo,
        clone_url,
        web_url,
    })
}

/// Extracts the first valid Git remote URL from clipboard or arbitrary text.
pub fn extract_clone_url_from_text(text: &str) -> Option<String> {
    for token in text.split_whitespace() {
        let candidate = token.trim_matches(|c: char| {
            matches!(
                c,
                '"' | '\'' | '<' | '>' | '(' | ')' | '[' | ']' | ',' | ';'
            )
        });
        if parse_remote_url(candidate).is_some() {
            return Some(candidate.to_string());
        }
    }
    None
}

fn resolve_git_config_path(repo_path: &Path) -> Option<PathBuf> {
    let dot_git = repo_path.join(".git");
    if dot_git.is_dir() {
        let cfg = dot_git.join("config");
        return cfg.is_file().then_some(cfg);
    }
    if dot_git.is_file() {
        let mut buf = String::new();
        File::open(&dot_git)
            .ok()?
            .take(16 * 1024)
            .read_to_string(&mut buf)
            .ok()?;
        let gitdir_raw = buf.lines().find_map(|l| {
            let t = l.trim();
            t.strip_prefix("gitdir:").map(str::trim)
        })?;
        let gitdir = {
            let p = Path::new(gitdir_raw);
            if p.is_absolute() {
                p.to_path_buf()
            } else {
                repo_path.join(p)
            }
        };
        let commondir_file = gitdir.join("commondir");
        if commondir_file.is_file() {
            let mut cbuf = String::new();
            if File::open(&commondir_file)
                .ok()
                .and_then(|f| f.take(4 * 1024).read_to_string(&mut cbuf).ok())
                .is_some()
            {
                let rel = cbuf.trim();
                if !rel.is_empty() {
                    let common = if Path::new(rel).is_absolute() {
                        PathBuf::from(rel)
                    } else {
                        gitdir.join(rel)
                    };
                    let cfg = common.join("config");
                    if cfg.is_file() {
                        return Some(cfg);
                    }
                }
            }
        }
        let cfg = gitdir.join("config");
        if cfg.is_file() {
            return Some(cfg);
        }
    }
    let bare_cfg = repo_path.join("config");
    (bare_cfg.is_file() && repo_path.join("HEAD").is_file()).then_some(bare_cfg)
}

/// Reads the primary remote fetch URL (`origin` if configured, otherwise the first remote)
/// directly from `.git/config` using a bounded 256 KiB read without spawning `git`.
pub fn read_primary_remote_url(repo_path: &Path) -> Option<String> {
    const MAX_CONFIG_BYTES: u64 = 256 * 1024;
    let cfg_path = resolve_git_config_path(repo_path)?;
    let mut contents = String::new();
    File::open(cfg_path)
        .ok()?
        .take(MAX_CONFIG_BYTES)
        .read_to_string(&mut contents)
        .ok()?;

    let mut current_remote: Option<String> = None;
    let mut origin_url: Option<String> = None;
    let mut first_url: Option<String> = None;

    for raw in contents.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            let header = &line[1..line.len() - 1];
            current_remote = header
                .strip_prefix("remote \"")
                .and_then(|rest| rest.strip_suffix('"'))
                .map(ToString::to_string);
            continue;
        }
        if current_remote.is_some()
            && let Some((key, val)) = line.split_once('=')
            && key.trim().eq_ignore_ascii_case("url")
        {
            let url = val.trim().trim_matches('"').to_string();
            if url.is_empty() {
                continue;
            }
            if current_remote.as_deref() == Some("origin") {
                origin_url = Some(url);
                break;
            }
            if first_url.is_none() {
                first_url = Some(url);
            }
        }
    }

    origin_url.or(first_url)
}
