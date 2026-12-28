use crate::git::{
    HostingProvider, extract_clone_url_from_text, parse_remote_url, read_primary_remote_url, resolve_clone_source,
};
use pretty_assertions::assert_eq;
use std::fs;
use tempfile::TempDir;

#[test]
fn parses_https_and_scp_urls_and_strips_userinfo_from_web_url() {
    let gh = parse_remote_url("https://token123@github.com/octocat/Hello-World.git").expect("parse https github");
    assert_eq!(gh.provider, HostingProvider::GitHub);
    assert_eq!(gh.host, "github.com");
    assert_eq!(gh.owner.as_deref(), Some("octocat"));
    assert_eq!(gh.repo.as_deref(), Some("Hello-World"));
    assert_eq!(gh.web_url.as_deref(), Some("https://github.com/octocat/Hello-World"));

    let scp = parse_remote_url("git@gitlab.com:team/subteam/pathfinder.git").expect("parse scp gitlab");
    assert_eq!(scp.provider, HostingProvider::GitLab);
    assert_eq!(scp.owner.as_deref(), Some("team/subteam"));
    assert_eq!(scp.repo.as_deref(), Some("pathfinder"));
    assert_eq!(scp.web_url.as_deref(), Some("https://gitlab.com/team/subteam/pathfinder"));
}

#[test]
fn resolves_owner_repo_shorthand_for_selected_provider() {
    let cb =
        resolve_clone_source("forgejo/forgejo", HostingProvider::Codeberg).expect("resolve codeberg shorthand");
    assert_eq!(cb.provider, HostingProvider::Codeberg);
    assert_eq!(cb.clone_url, "https://codeberg.org/forgejo/forgejo.git");

    let srht =
        resolve_clone_source("~sircmpwn/hare", HostingProvider::SourceHut).expect("resolve sourcehut shorthand");
    assert_eq!(srht.provider, HostingProvider::SourceHut);
    assert_eq!(srht.clone_url, "https://git.sr.ht/~sircmpwn/hare.git");

    assert_eq!(resolve_clone_source("owner/repo", HostingProvider::Generic), None);
}

#[test]
fn extracts_clone_url_from_clipboard_text() {
    let text = "Check out <https://github.com/bariskisir/pathfinder.git>, looks great!";
    assert_eq!(extract_clone_url_from_text(text).as_deref(), Some("https://github.com/bariskisir/pathfinder.git"));

    let ssh = "Clone with: git@codeberg.org:org/project.git";
    assert_eq!(extract_clone_url_from_text(ssh).as_deref(), Some("git@codeberg.org:org/project.git"));

    assert_eq!(extract_clone_url_from_text("just some plain text"), None);
}

#[test]
fn reads_primary_remote_url_from_dot_git_config_and_worktree() {
    let dir = TempDir::new().unwrap();
    let repo_root = dir.path().join("repo");
    fs::create_dir_all(repo_root.join(".git")).unwrap();
    fs::write(
        repo_root.join(".git/config"),
        "[remote \"upstream\"]\n\turl = https://gitlab.com/team/up.git\n[remote \"origin\"]\n\turl = git@github.com:bariskisir/pathfinder.git\n",
    )
    .unwrap();

    assert_eq!(read_primary_remote_url(&repo_root).as_deref(), Some("git@github.com:bariskisir/pathfinder.git"));

    let common_dir = dir.path().join("main-git");
    let wt_gitdir = common_dir.join("worktrees/feat");
    fs::create_dir_all(&wt_gitdir).unwrap();
    fs::write(common_dir.join("config"), "[remote \"bitbucket\"]\n\turl = https://bitbucket.org/org/repo.git\n")
        .unwrap();
    fs::write(wt_gitdir.join("commondir"), "../..\n").unwrap();

    let wt_root = dir.path().join("feat-wt");
    fs::create_dir_all(&wt_root).unwrap();
    fs::write(wt_root.join(".git"), format!("gitdir: {}\n", wt_gitdir.display())).unwrap();

    assert_eq!(read_primary_remote_url(&wt_root).as_deref(), Some("https://bitbucket.org/org/repo.git"));

    let local_only = dir.path().join("local");
    fs::create_dir_all(local_only.join(".git")).unwrap();
    fs::write(local_only.join(".git/config"), "[core]\n\tbare = false\n").unwrap();
    assert_eq!(read_primary_remote_url(&local_only), None);
}

#[test]
fn preserves_web_ports_and_matches_provider_labels() {
    let parsed = parse_remote_url("https://user@git.example.org:8443/team/repo.git").unwrap();
    assert_eq!(parsed.web_url.as_deref(), Some("https://git.example.org:8443/team/repo"));
    assert_eq!(HostingProvider::from_host("unrelatedgithub.net"), HostingProvider::Generic);
}

#[test]
fn commit_web_links_use_provider_routes_and_strip_userinfo() {
    let hash = "abc12345".repeat(5);
    for (url, path) in [
        ("https://user@example.invalid@github.com/org/repo.git?key=example", "github.com/org/repo/commit"),
        ("git@gitlab.com:org/sub/repo.git", "gitlab.com/org/sub/repo/-/commit"),
        ("git@bitbucket.org:org/repo.git", "bitbucket.org/org/repo/commits"),
        ("git@ssh.dev.azure.com:v3/org/project/repo", "dev.azure.com/org/project/_git/repo/commit"),
    ] {
        let remote = parse_remote_url(url).unwrap();
        assert_eq!(remote.commit_url(&hash), Some(format!("https://{path}/{hash}")));
        assert!(remote.commit_url("HEAD").is_none());
    }
    assert!(parse_remote_url("ssh://git@example.invalid/team/demo.git").unwrap().commit_url(&hash).is_none());
}
