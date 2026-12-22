use crate::common::spawn_mock_server;
use pathfinder_review::{
    MergePullRequestMethod, PullRequestState, ReviewClient, ReviewDecision, ReviewError,
    ReviewProviderKind, ReviewTarget,
};
use pretty_assertions::assert_eq;

#[test]
fn gitlab_client_workflow_and_unauthorized_redaction() {
    let (base, rx, handle) = spawn_mock_server(4, |line, path, _| {
        if path.contains("/merge_requests?state=opened") {
            (
                200,
                r#"[{"iid":12,"title":"GitLab MR","state":"opened","author":{"username":"dev"},"source_branch":"dev","target_branch":"main","web_url":"https://gitlab.com/g/p/-/merge_requests/12","updated_at":"2026-12-22","draft":false,"sha":"deadbeef"}]"#.to_string(),
            )
        } else if line.starts_with("POST") && path.ends_with("/approve") {
            (200, r#"{"approved":true}"#.to_string())
        } else if line.starts_with("POST") && path.ends_with("/notes") {
            (201, r#"{"id":5}"#.to_string())
        } else {
            (
                401,
                r#"{"message":"token rejected glpat_secret_abc"}"#.to_string(),
            )
        }
    });

    let target = ReviewTarget {
        provider: ReviewProviderKind::GitLab,
        host: "gitlab.com".into(),
        api_base_url: base,
        owner: "g".into(),
        repo: "p".into(),
        project_path: "g/p".into(),
    };
    let secret = "glpat_secret_abc";
    let client = ReviewClient::new(target, secret).expect("client");

    let list = client
        .list_pull_requests(PullRequestState::Open)
        .expect("list mrs");
    assert_eq!(list[0].number, 12);

    client
        .submit_review(12, ReviewDecision::Approve, Some("Approved cleanly"))
        .expect("approve + note");

    let err = client
        .merge_pull_request(12, MergePullRequestMethod::Merge)
        .expect_err("401 unauthorized");
    assert!(matches!(err, ReviewError::Unauthorized(_)));
    assert!(!err.to_string().contains(secret));

    for _ in 0..4 {
        let (_line, raw) = rx.recv().expect("recorded request");
        assert!(
            raw.to_ascii_lowercase()
                .contains(&format!("private-token: {secret}"))
        );
    }
    handle.join().expect("server thread");
}
