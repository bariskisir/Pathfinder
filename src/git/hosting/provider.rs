use serde::{Deserialize, Serialize};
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

    pub fn from_host(host: &str) -> Self {
        let lower = host.trim().to_ascii_lowercase();
        let host_only = lower.split(':').next().unwrap_or(&lower).trim_end_matches('.');
        if host_only == "github.com" || host_only.ends_with(".github.com") || host_only.starts_with("github.") {
            HostingProvider::GitHub
        } else if host_only == "gitlab.com"
            || host_only.ends_with(".gitlab.com")
            || host_only.starts_with("gitlab.")
        {
            HostingProvider::GitLab
        } else if host_only.ends_with(".bitbucket.org") || host_only.starts_with("bitbucket.") {
            HostingProvider::Bitbucket
        } else if host_only == "dev.azure.com"
            || host_only == "ssh.dev.azure.com"
            || host_only.ends_with(".visualstudio.com")
            || host_only == "vs-ssh.visualstudio.com"
        {
            HostingProvider::AzureDevOps
        } else if host_only == "codeberg.org" {
            HostingProvider::Codeberg
        } else if host_only.ends_with(".forgejo.org") || host_only.starts_with("forgejo.") {
            HostingProvider::Forgejo
        } else if host_only == "gitea.com" || host_only.starts_with("gitea.") {
            HostingProvider::Gitea
        } else if host_only == "git.sr.ht" || host_only.ends_with(".sr.ht") {
            HostingProvider::SourceHut
        } else {
            HostingProvider::Generic
        }
    }
}
