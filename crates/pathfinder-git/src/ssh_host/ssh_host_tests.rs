use super::parse::{
    KnownHostsMatch, check_known_hosts_content, compute_sha256_fingerprint,
    convert_msys_drive_path, friendly_key_type, known_hosts_host_token, parse_ssh_stderr_hints,
    parse_ssh_url, remove_plain_known_hosts_entries,
};
use super::probe::{
    parse_keyscan_output, parse_ssh_command_flags, parse_ssh_dash_g_output, select_best_key,
};
use super::{
    SshHostKeyStatus, SshHostVerificationPrompt, accept_ssh_host_key,
    is_ssh_host_key_changed_stderr, is_ssh_host_key_error, is_ssh_host_key_stderr,
};
use crate::error::GitError;
use crate::runner::SystemGitRunner;
use pretty_assertions::assert_eq;
use std::fs;
use std::path::PathBuf;

// Public GitHub Ed25519 host key (publicly published by GitHub documentation).
const GITHUB_ED25519_B64: &str =
    "AAAAC3NzaC1lZDI1NTE5AAAAIOMqqnkVzrm0SdG6UOoqKLsabgH5C9okWi0dh2l9GKJl";
const GITHUB_ED25519_FP: &str = "SHA256:+DiY3wvvV6TuJJhbpZisF/zLDA0zPMSvHdkr4UvCOqU";

// Public GitHub ECDSA host key (publicly published by GitHub documentation).
const GITHUB_ECDSA_B64: &str = "AAAAE2VjZHNhLXNoYTItbmlzdHAyNTYAAAAIbmlzdHAyNTYAAABBBEmKSENjQEezOmxkZMy7opKgwFB9nkt5YRrYMjNuG5N87uRgg6CLrbo5wAdT/y6v0mKV0U2w0WZ2YB/++Tpockg=";
const GITHUB_ECDSA_FP: &str = "SHA256:p2QAMXNIC1TJYWeIOttrVc98/R1BUFWu3/LiyKgUfQM";

#[test]
fn detects_unknown_and_changed_ssh_host_key_stderr() {
    let unknown_stderr = "Host key verification failed.\nfatal: Could not read from remote repository.\n\nPlease make sure you have the correct access rights\nand the repository exists.";
    assert!(is_ssh_host_key_stderr(unknown_stderr));
    assert!(!is_ssh_host_key_changed_stderr(unknown_stderr));

    let changed_stderr = "\
@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@
@    WARNING: REMOTE HOST IDENTIFICATION HAS CHANGED!     @
@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@
IT IS POSSIBLE THAT SOMEONE IS DOING SOMETHING NASTY!
The fingerprint for the ED25519 key sent by the remote host is
SHA256:+DiY3wvvV6TuJJhbpZisF/zLDA0zPMSvHdkr4UvCOqU.
Offending ED25519 key in /home/alice/.ssh/known_hosts:3
Host key for github.com has changed and you have requested strict checking.
Host key verification failed.
fatal: Could not read from remote repository.";
    assert!(is_ssh_host_key_stderr(changed_stderr));
    assert!(is_ssh_host_key_changed_stderr(changed_stderr));

    let auth_err = "git@github.com: Permission denied (publickey).\nfatal: Could not read from remote repository.";
    assert!(!is_ssh_host_key_stderr(auth_err));

    let cmd_err = GitError::CommandFailed {
        command: "git pull".into(),
        exit_code: Some(1),
        stderr: unknown_stderr.into(),
    };
    assert!(is_ssh_host_key_error(&cmd_err));
    assert!(!is_ssh_host_key_error(&GitError::InvalidInput("x".into())));
}

#[test]
fn parses_all_git_ssh_url_forms_and_rejects_non_ssh() {
    let scp = parse_ssh_url("git@github.com:bariskisir/Pathfinder.git").unwrap();
    assert_eq!(scp.host, "github.com");
    assert_eq!(scp.port, None);

    let scheme_default = parse_ssh_url("ssh://git@gitlab.com/org/repo.git").unwrap();
    assert_eq!(scheme_default.host, "gitlab.com");
    assert_eq!(scheme_default.port, None);

    let scheme_port = parse_ssh_url("ssh://git@git.example.com:2222/org/repo.git").unwrap();
    assert_eq!(scheme_port.host, "git.example.com");
    assert_eq!(scheme_port.port, Some(2222));

    let git_plus_ssh = parse_ssh_url("git+ssh://user@corp.local:2200/team/app").unwrap();
    assert_eq!(git_plus_ssh.host, "corp.local");
    assert_eq!(git_plus_ssh.port, Some(2200));

    let ipv6 = parse_ssh_url("ssh://git@[2001:db8::1]:2222/org/repo.git").unwrap();
    assert_eq!(ipv6.host, "2001:db8::1");
    assert_eq!(ipv6.port, Some(2222));

    let bracketed_scp = parse_ssh_url("[git@git.internal:2222]:team/repo.git").unwrap();
    assert_eq!(bracketed_scp.host, "git.internal");
    assert_eq!(bracketed_scp.port, Some(2222));

    let alias = parse_ssh_url("my-work-gh:org/repo.git").unwrap();
    assert_eq!(alias.host, "my-work-gh");
    assert_eq!(alias.port, None);

    assert_eq!(parse_ssh_url("https://github.com/org/repo.git"), None);
    assert_eq!(parse_ssh_url("http://github.com/org/repo.git"), None);
    assert_eq!(parse_ssh_url("file:///tmp/repo"), None);
    assert_eq!(parse_ssh_url("git://example.com/repo.git"), None);
    assert_eq!(parse_ssh_url(r"C:\Users\black\repo"), None);
    assert_eq!(parse_ssh_url("D:/work/repo"), None);
    assert_eq!(parse_ssh_url("/tmp/local-repo"), None);
    assert_eq!(parse_ssh_url("./relative/repo"), None);
}

#[test]
fn computes_exact_openssh_sha256_fingerprints() {
    assert_eq!(
        compute_sha256_fingerprint(GITHUB_ED25519_B64).as_deref(),
        Some(GITHUB_ED25519_FP)
    );
    assert_eq!(
        compute_sha256_fingerprint(GITHUB_ECDSA_B64).as_deref(),
        Some(GITHUB_ECDSA_FP)
    );
    assert_eq!(compute_sha256_fingerprint("not-valid-base64!!!"), None);
    assert_eq!(friendly_key_type("ssh-ed25519"), "Ed25519");
    assert_eq!(friendly_key_type("ecdsa-sha2-nistp256"), "ECDSA");
    assert_eq!(friendly_key_type("ssh-rsa"), "RSA");
    assert_eq!(known_hosts_host_token("GitHub.com", 22), "github.com");
    assert_eq!(
        known_hosts_host_token("Git.Example.com", 2222),
        "[git.example.com]:2222"
    );
}

#[test]
fn parses_changed_host_stderr_hints_and_selects_matching_key() {
    let stderr = "\
@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@
@    WARNING: REMOTE HOST IDENTIFICATION HAS CHANGED!     @
@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@
The fingerprint for the ECDSA key sent by the remote host is
SHA256:p2QAMXNIC1TJYWeIOttrVc98/R1BUFWu3/LiyKgUfQM.
Offending ECDSA key in /tmp/test_known_hosts:7
Host key for [git.example.com]:2222 has changed and you have requested strict checking.
Host key verification failed.";

    let hints = parse_ssh_stderr_hints(stderr);
    assert!(hints.changed);
    assert_eq!(hints.host.as_deref(), Some("git.example.com"));
    assert_eq!(hints.port, Some(2222));
    assert_eq!(hints.offending_key_type.as_deref(), Some("ECDSA"));
    assert_eq!(hints.fingerprint.as_deref(), Some(GITHUB_ECDSA_FP));
    assert_eq!(
        hints.offending_known_hosts,
        Some(PathBuf::from("/tmp/test_known_hosts"))
    );
    assert_eq!(hints.offending_hosts, vec!["[git.example.com]:2222"]);

    let keyscan = format!(
        "# github.com:22 SSH-2.0-test\ngithub.com ssh-ed25519 {GITHUB_ED25519_B64}\ngithub.com ecdsa-sha2-nistp256 {GITHUB_ECDSA_B64}\n"
    );
    let keys = parse_keyscan_output(&keyscan);
    assert_eq!(keys.len(), 2);

    // When stderr mentions the ECDSA fingerprint, select ECDSA even if Ed25519 is preferred.
    let picked = select_best_key(
        &keys,
        &hints,
        &["ssh-ed25519".to_string(), "ecdsa-sha2-nistp256".to_string()],
    )
    .unwrap();
    assert_eq!(picked.key_type, "ecdsa-sha2-nistp256");

    // Without hints, prefer Ed25519 per OpenSSH algorithm list.
    let default_hints = parse_ssh_stderr_hints("Host key verification failed.");
    let default_picked = select_best_key(
        &keys,
        &default_hints,
        &[
            "ssh-ed25519-cert-v01@openssh.com".to_string(),
            "ssh-ed25519".to_string(),
            "ecdsa-sha2-nistp256".to_string(),
        ],
    )
    .unwrap();
    assert_eq!(default_picked.key_type, "ssh-ed25519");
}

#[test]
fn parses_ssh_dash_g_and_command_overrides_and_msys_paths() {
    let dash_g = "\
hostname gitlab.corp.internal
port 2222
hostkeyalias corp-gitlab
userknownhostsfile /c/Users/dev/.ssh/known_hosts /c/Users/dev/.ssh/known_hosts2
hostkeyalgorithms ssh-ed25519,ecdsa-sha2-nistp256,rsa-sha2-512
";
    let cfg = parse_ssh_dash_g_output(dash_g);
    assert_eq!(cfg.hostname.as_deref(), Some("gitlab.corp.internal"));
    assert_eq!(cfg.port, Some(2222));
    assert_eq!(cfg.host_key_alias.as_deref(), Some("corp-gitlab"));
    assert_eq!(
        cfg.host_key_algorithms,
        vec!["ssh-ed25519", "ecdsa-sha2-nistp256", "rsa-sha2-512"]
    );

    assert_eq!(
        convert_msys_drive_path("/c/Users/dev/.ssh/known_hosts"),
        Some(PathBuf::from(r"C:\Users\dev\.ssh\known_hosts"))
    );
    assert_eq!(convert_msys_drive_path("/home/dev/.ssh/known_hosts"), None);

    let ov = parse_ssh_command_flags(
        "ssh -i ~/.ssh/id_work -F /tmp/custom_ssh_cfg -o UserKnownHostsFile=/tmp/kh_custom",
    );
    assert_eq!(ov.config_file, Some(PathBuf::from("/tmp/custom_ssh_cfg")));
    assert_eq!(ov.known_hosts_file, Some(PathBuf::from("/tmp/kh_custom")));
}

#[test]
fn checks_and_updates_known_hosts_for_unknown_and_changed_hosts() {
    let existing = "# comment line\nother.example.com ssh-ed25519 AAAAOTHER\ngithub.com,140.82.121.3 ssh-ed25519 AAAAOLDKEY\n";
    assert_eq!(
        check_known_hosts_content(existing, "github.com", "ssh-ed25519", GITHUB_ED25519_B64),
        KnownHostsMatch::Mismatch
    );
    assert_eq!(
        check_known_hosts_content(existing, "gitlab.com", "ssh-ed25519", GITHUB_ED25519_B64),
        KnownHostsMatch::Missing
    );

    let stripped = remove_plain_known_hosts_entries(existing, &["github.com".to_string()]);
    assert!(stripped.contains("other.example.com ssh-ed25519 AAAAOTHER"));
    assert!(stripped.contains("140.82.121.3 ssh-ed25519 AAAAOLDKEY"));
    assert!(!stripped.contains("github.com"));

    // End-to-end file test in a temp directory for Unknown -> Accept -> Deduplicate -> Changed -> Accept.
    let dir = tempfile::tempdir().unwrap();
    let kh_path = dir.path().join(".ssh").join("known_hosts");
    let runner = SystemGitRunner::default();

    let prompt_unknown = SshHostVerificationPrompt {
        status: SshHostKeyStatus::Unknown,
        server_display: "github.com:22".into(),
        known_hosts_entry_host: "github.com".into(),
        key_type: "ssh-ed25519".into(),
        key_type_display: "Ed25519".into(),
        key_base64: GITHUB_ED25519_B64.into(),
        fingerprint: GITHUB_ED25519_FP.into(),
        known_hosts_path: kh_path.clone(),
        offending_hosts: Vec::new(),
        details: "Host key verification failed.".into(),
    };

    accept_ssh_host_key(&prompt_unknown, &runner).unwrap();
    let after_first = fs::read_to_string(&kh_path).unwrap();
    assert_eq!(
        after_first,
        format!("github.com ssh-ed25519 {GITHUB_ED25519_B64}\n")
    );
    assert_eq!(
        check_known_hosts_content(
            &after_first,
            "github.com",
            "ssh-ed25519",
            GITHUB_ED25519_B64
        ),
        KnownHostsMatch::ExactMatch
    );

    // Accepting again does not duplicate the entry.
    accept_ssh_host_key(&prompt_unknown, &runner).unwrap();
    assert_eq!(fs::read_to_string(&kh_path).unwrap(), after_first);

    // Add an unrelated host, then accept a Changed key for github.com.
    fs::write(
        &kh_path,
        "other.host ssh-ed25519 AAAAKEEP\ngithub.com ssh-ed25519 AAAAOLDKEY",
    )
    .unwrap();
    let prompt_changed = SshHostVerificationPrompt {
        status: SshHostKeyStatus::Changed,
        offending_hosts: vec!["github.com".into()],
        ..prompt_unknown
    };
    accept_ssh_host_key(&prompt_changed, &runner).unwrap();
    let after_changed = fs::read_to_string(&kh_path).unwrap();
    assert!(after_changed.contains("other.host ssh-ed25519 AAAAKEEP"));
    assert!(!after_changed.contains("AAAAOLDKEY"));
    assert!(after_changed.contains(&format!("github.com ssh-ed25519 {GITHUB_ED25519_B64}")));
}
