use pretty_assertions::assert_eq;

use super::redact_git_arg;
use super::redact_text_secrets;

#[test]
fn redacts_https_user_and_password_preserving_host_and_path() {
    let input = "https://alice:ghp_secretToken123@github.com/org/repo.git";
    assert_eq!(
        redact_git_arg(input),
        "https://alice:***@github.com/org/repo.git"
    );
}

#[test]
fn redacts_https_token_only_userinfo() {
    let input = "https://ghp_secretToken123@github.com/org/repo.git";
    assert_eq!(redact_git_arg(input), "https://***@github.com/org/repo.git");
}

#[test]
fn preserves_standard_ssh_git_username() {
    let input = "ssh://git@github.com/bariskisir/pathfinder.git";
    assert_eq!(redact_git_arg(input), input);
}

#[test]
fn redacts_git_config_extraheader_arguments() {
    assert_eq!(
        redact_git_arg("http.extraHeader=Authorization: Bearer supersecret"),
        "http.extraHeader=***"
    );
    assert_eq!(
        redact_git_arg("http.https://example.com/.extraheader=Basic dXNlcjpwYXNz"),
        "http.https://example.com/.extraheader=***"
    );
}

#[test]
fn redacts_embedded_urls_and_authorization_headers_in_stderr() {
    let stderr = "fatal: repository 'https://user:pass123@example.com/team/app.git/' not found\nAuthorization: Bearer top-secret\n";
    let expected = "fatal: repository 'https://user:***@example.com/team/app.git/' not found\nAuthorization: ***\n";
    assert_eq!(redact_text_secrets(stderr), expected);
}
