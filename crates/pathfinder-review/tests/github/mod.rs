use crate::common::spawn_mock_server;
use pathfinder_review::{
    CreatePullRequestRequest, MergePullRequestMethod, PullRequestState, ReviewClient,
    ReviewDecision, ReviewProviderKind, ReviewTarget,
};
use pretty_assertions::assert_eq;

#[test]
fn github_client_workflow_and_token_redaction() {
    let (base, rx, handle) = spawn_mock_server(7, |_, path, _| {
        if path.starts_with("/repos/org/app/pulls?") {
            (
                200,
                r#"[{"number":42,"title":"Add review board","state":"open","user":{"login":"alice"},"head":{"ref":"feat","sha":"abc123"},"base":{"ref":"main","sha":"def456"},"html_url":"https://github.com/org/app/pull/42","updated_at":"2026-12-22T00:00:00Z","draft":false}]"#.to_string(),
            )
        } else if path == "/repos/org/app/pulls/42" {
            (
                200,
                r#"{"number":42,"title":"Add review board","state":"open","user":{"login":"alice"},"head":{"ref":"feat","sha":"abc123"},"base":{"ref":"main","sha":"def456"},"html_url":"https://github.com/org/app/pull/42","updated_at":"2026-12-22T00:00:00Z","draft":false,"body":"Body text","mergeable":true}"#.to_string(),
            )
        } else if path.starts_with("/repos/org/app/issues/42/comments") {
            (
                200,
                r#"[{"id":7,"user":{"login":"bob"},"body":"Looks good","created_at":"2026-12-22T01:00:00Z"}]"#.to_string(),
            )
        } else if path.starts_with("/repos/org/app/commits/abc123/check-runs") {
            (
                200,
                r#"{"check_runs":[{"name":"ci","status":"completed","conclusion":"success"}]}"#
                    .to_string(),
            )
        } else if path == "/repos/org/app/pulls" {
            (
                201,
                r#"{"number":43,"title":"New PR","state":"open","user":{"login":"alice"},"head":{"ref":"topic","sha":"111"},"base":{"ref":"main","sha":"222"},"html_url":"https://github.com/org/app/pull/43","updated_at":"","draft":false}"#.to_string(),
            )
        } else if path == "/repos/org/app/pulls/42/reviews" {
            (200, r#"{"id":99}"#.to_string())
        } else if path == "/repos/org/app/pulls/42/merge" {
            (200, r#"{"merged":true}"#.to_string())
        } else {
            (
                401,
                r#"{"message":"bad token secret_gh_token_123"}"#.to_string(),
            )
        }
    });

    let target = ReviewTarget {
        provider: ReviewProviderKind::GitHub,
        host: "github.com".into(),
        api_base_url: base,
        owner: "org".into(),
        repo: "app".into(),
        project_path: "org/app".into(),
    };
    let secret = "secret_gh_token_123";
    let client = ReviewClient::new(target, secret).expect("client");
    assert!(!format!("{client:?}").contains(secret));

    let list = client
        .list_pull_requests(PullRequestState::Open)
        .expect("list prs");
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].number, 42);

    let detail = client.get_pull_request_detail(42).expect("detail");
    assert_eq!(detail.comments.len(), 1);
    assert_eq!(detail.checks[0].conclusion.as_deref(), Some("success"));

    let created = client
        .create_pull_request(&CreatePullRequestRequest {
            title: "New PR".into(),
            body: "desc".into(),
            source_branch: "topic".into(),
            target_branch: "main".into(),
            draft: false,
        })
        .expect("create");
    assert_eq!(created.number, 43);

    client
        .submit_review(42, ReviewDecision::Approve, Some("LGTM"))
        .expect("approve");
    client
        .merge_pull_request(42, MergePullRequestMethod::Squash)
        .expect("merge");

    for _ in 0..7 {
        let (_line, raw) = rx.recv().expect("recorded request");
        assert!(
            raw.to_ascii_lowercase()
                .contains(&format!("authorization: bearer {secret}"))
        );
    }
    handle.join().expect("server thread");
}
