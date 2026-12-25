use super::common::{spawn_mock_server, spawn_mock_server_with_headers};
use crate::review::{
    CreatePullRequestRequest, DevicePollOutcome, GITHUB_OAUTH_CLIENT_ID, InlineCommentRequest,
    MergePullRequestMethod, MergePullRequestRequest, PR_PAGE_SIZE, PullRequestState, ReviewClient, ReviewDecision,
    ReviewError, ReviewProviderKind, ReviewTarget, poll_github_device_token_at, start_github_device_flow_at,
};

fn target(base_url: String) -> ReviewTarget {
    ReviewTarget {
        provider: ReviewProviderKind::GitHub,
        host: "github.com".to_string(),
        api_base_url: base_url,
        owner: "octo".to_string(),
        repo: "pathfinder".to_string(),
        project_path: "octo/pathfinder".to_string(),
        remote_name: "origin".to_string(),
    }
}

#[test]
fn github_lists_prs_and_loads_full_detail_with_checks_statuses_comments_and_files() {
    let (base_url, _rx, handle) = spawn_mock_server_with_headers(11, |_line, path, _| {
        match path {
        "/user" => (200, None, r#"{"login":"alice","name":"Alice"}"#.to_string()),
        p if p.starts_with("/repos/octo/pathfinder/pulls?") => (
            200,
            Some(r#"<https://api.github.com/repos/octo/pathfinder/pulls?state=open&page=2&per_page=10>; rel="next", <https://api.github.com/repos/octo/pathfinder/pulls?state=open&page=3&per_page=10>; rel="last""#.to_string()),
            r#"[{"number":12,"title":"Add feature","state":"open","user":{"login":"bob"},"head":{"ref":"feat/ui","sha":"deadbeef123","user":{"login":"bob"}},"base":{"ref":"main","user":{"login":"octo"}},"html_url":"https://github.com/octo/pathfinder/pull/12","created_at":"2026-01-01","updated_at":"2026-01-02","draft":true,"labels":[{"name":"ui","color":"0969da"}]}]"#.to_string(),
        ),
        p if p.starts_with("/search/issues?") => (
            200,
            None,
            r#"{"total_count":25,"items":[{"number":7,"title":"Merged fix","state":"closed","user":{"login":"bob"},"html_url":"https://github.com/octo/pathfinder/pull/7","created_at":"2026-01-01","updated_at":"2026-01-02","draft":false,"pull_request":{"merged_at":"2026-01-03T00:00:00Z"}}]}"#.to_string(),
        ),
        "/repos/octo/pathfinder/pulls/12" => (
            200,
            None,
            r#"{"number":12,"title":"Add feature","state":"open","user":{"login":"bob"},"head":{"ref":"feat/ui","sha":"deadbeef123","user":{"login":"bob"}},"base":{"ref":"main","user":{"login":"octo"}},"html_url":"https://github.com/octo/pathfinder/pull/12","created_at":"2026-01-01","updated_at":"2026-01-02","draft":false,"body":"Detailed PR body","mergeable":true,"additions":10,"deletions":2,"changed_files":1,"commits":1}"#.to_string(),
        ),
        p if p.starts_with("/repos/octo/pathfinder/issues/12/comments") => (
            200,
            None,
            r#"[{"id":1,"user":{"login":"carol"},"body":"Looks good","created_at":"2026-01-02"}]"#.to_string(),
        ),
        p if p.starts_with("/repos/octo/pathfinder/pulls/12/comments") => (
            200,
            None,
            r#"[{"id":2,"user":{"login":"carol"},"body":"Nit line 5","created_at":"2026-01-02","path":"src/lib.rs","line":5,"side":"RIGHT"}]"#.to_string(),
        ),
        p if p.starts_with("/repos/octo/pathfinder/pulls/12/reviews") => (
            200,
            None,
            r#"[{"id":3,"user":{"login":"alice"},"state":"APPROVED","body":"LGTM","submitted_at":"2026-01-02"}]"#.to_string(),
        ),
        p if p.starts_with("/repos/octo/pathfinder/pulls/12/files") => (
            200,
            None,
            r#"[{"filename":"src/lib.rs","status":"modified","additions":1,"deletions":1,"changes":2,"patch":"@@ -4,1 +4,1 @@\n-a\n+b"}]"#.to_string(),
        ),
        p if p.starts_with("/repos/octo/pathfinder/pulls/12/commits") => (
            200,
            None,
            r#"[{"sha":"deadbeef123","commit":{"message":"Implement UI","author":{"name":"Bob","date":"2026-01-01"}},"author":{"login":"bob"}}]"#.to_string(),
        ),
        p if p.starts_with("/repos/octo/pathfinder/commits/deadbeef123/check-runs") => (
            200,
            None,
            r#"{"check_runs":[{"name":"cargo test","status":"completed","conclusion":"success","app":{"name":"GitHub Actions"}}]}"#.to_string(),
        ),
        p if p.starts_with("/repos/octo/pathfinder/commits/deadbeef123/status") => (
            200,
            None,
            r#"{"statuses":[{"context":"ci/lint","state":"success"}]}"#.to_string(),
        ),
        _ => (404, None, r#"{"message":"not found"}"#.to_string()),
    }
    });

    let user = ReviewClient::verify_token(ReviewProviderKind::GitHub, &base_url, "ghp_test123").unwrap();
    assert_eq!(user.login, "alice");

    let client = ReviewClient::new(target(base_url), "ghp_test123").unwrap();
    let page = client.list_pull_requests(PullRequestState::Open, 1, PR_PAGE_SIZE, None).unwrap();
    assert_eq!(page.items.len(), 1);
    assert_eq!(page.page, 1);
    assert!(page.has_next);
    assert_eq!(page.total_pages, Some(3));
    assert!(page.items[0].is_fork);
    assert!(page.items[0].draft);

    let search_page = client.list_pull_requests(PullRequestState::Merged, 1, PR_PAGE_SIZE, Some("fix")).unwrap();
    assert_eq!(search_page.items.len(), 1);
    assert_eq!(search_page.items[0].state, PullRequestState::Merged);
    assert_eq!(search_page.total_count, Some(25));
    assert_eq!(search_page.total_pages, Some(3));
    assert!(search_page.has_next);

    let detail = client.get_pull_request_detail(12).unwrap();
    assert_eq!(detail.mergeable, Some(true));
    assert_eq!(detail.comments.len(), 1);
    assert_eq!(detail.review_comments.len(), 1);
    assert_eq!(detail.reviews.len(), 1);
    assert_eq!(detail.files.len(), 1);
    assert_eq!(detail.commits.len(), 1);
    assert_eq!(detail.checks.len(), 2);
    handle.join().unwrap();
}

#[test]
fn github_mutations_and_secret_redaction_work() {
    let (base_url, rx, handle) = spawn_mock_server(12, |line, path, _| {
        if path == "/repos/octo/pathfinder" {
            return (
                200,
                r#"{"default_branch":"main","parent":{"name":"pathfinder","owner":{"login":"upstream-org"},"default_branch":"main"}}"#.to_string(),
            );
        }
        if path.starts_with("/repos/octo/pathfinder/branches") {
            return (200, r#"[{"name":"main"},{"name":"feat"}]"#.to_string());
        }
        if path.ends_with("/pulls") && line.starts_with("POST") {
            return (
                200,
                r#"{"number":15,"title":"New PR","state":"open","user":{"login":"alice"},"head":{"ref":"feat","sha":"abc"},"base":{"ref":"main"},"html_url":"https://github.com/octo/pathfinder/pull/15"}"#.to_string(),
            );
        }
        if path.ends_with("/git/refs/heads/feat") && line.starts_with("DELETE") {
            return (204, String::new());
        }
        if path.ends_with("/pulls/99") && line.starts_with("PATCH") {
            return (
                200,
                r#"{"number":99,"title":"Closed PR","state":"closed","user":{"login":"alice"},"head":{"ref":"feat","sha":"abc"},"base":{"ref":"main"},"html_url":"https://github.com/octo/pathfinder/pull/99"}"#.to_string(),
            );
        }
        if path.ends_with("/pulls/15/reviews") && line.starts_with("POST") {
            return (200, r#"{"ok":true}"#.to_string());
        }
        if path.ends_with("/pulls/16/reviews") && line.starts_with("POST") {
            return (
                422,
                r#"{"message":"Unprocessable Entity","errors":["Can not approve your own pull request"]}"#
                    .to_string(),
            );
        }
        if path.contains("999") {
            return (401, r#"{"message":"bad token ghp_supersecret"}"#.to_string());
        }
        (200, r#"{"ok":true}"#.to_string())
    });

    let client = ReviewClient::new(target(base_url), "ghp_supersecret").unwrap();
    let created = client
        .create_pull_request(&CreatePullRequestRequest {
            title: "New PR".to_string(),
            body: "Body".to_string(),
            source_owner: None,
            source_branch: "feat".to_string(),
            target_branch: "main".to_string(),
            draft: false,
        })
        .unwrap();
    assert_eq!(created.number, 15);

    let fork_created = client
        .create_pull_request(&CreatePullRequestRequest {
            title: "Fork PR".to_string(),
            body: "Body".to_string(),
            source_owner: Some("forkuser".to_string()),
            source_branch: "feat".to_string(),
            target_branch: "main".to_string(),
            draft: false,
        })
        .unwrap();
    assert_eq!(fork_created.number, 15);

    let (def_br, parent_opt) = client.get_repo_parent_and_default_branch().unwrap();
    assert_eq!(def_br.as_deref(), Some("main"));
    let parent = parent_opt.expect("fork parent target");
    assert_eq!(parent.project_path, "upstream-org/pathfinder");
    let branches = client.list_repo_branches().unwrap();
    assert_eq!(branches, vec!["main", "feat"]);

    client.post_comment(15, "Ship it").unwrap();
    client
        .post_inline_comment(
            15,
            &InlineCommentRequest {
                commit_id: "abc".to_string(),
                path: "src/main.rs".to_string(),
                line: 12,
                side: "RIGHT".to_string(),
                body: "Nice".to_string(),
                in_reply_to: None,
            },
        )
        .unwrap();
    client.submit_review(15, ReviewDecision::Approve, Some("LGTM")).unwrap();
    client
        .merge_pull_request(
            15,
            &MergePullRequestRequest {
                method: MergePullRequestMethod::Squash,
                commit_title: Some("Merge PR #15".to_string()),
                commit_message: None,
                head_sha: Some("abc".to_string()),
                delete_remote_branch: true,
            },
            Some("feat"),
            false,
        )
        .unwrap();
    let closed = client.update_pull_request_state(99, true).unwrap();
    assert_eq!(closed.state, PullRequestState::Closed);

    let err = client.post_comment(999, "fail").unwrap_err();
    match err {
        ReviewError::Unauthorized(msg) => assert!(!msg.contains("ghp_supersecret")),
        other => panic!("expected Unauthorized, got {other:?}"),
    }

    let own_pr_err = client.submit_review(16, ReviewDecision::Approve, None).unwrap_err();
    match own_pr_err {
        ReviewError::HttpStatus { status: 422, message } => {
            assert!(message.contains("Can not approve your own pull request"), "got: {message}");
        }
        other => panic!("expected 422 HttpStatus, got {other:?}"),
    }

    handle.join().unwrap();
    let reqs: Vec<_> = rx.try_iter().collect();
    assert_eq!(reqs.len(), 12);
    assert!(reqs.iter().any(|(_, body)| body.contains("forkuser:feat")));
}

#[test]
fn github_oauth_device_flow_handles_all_poll_outcomes() {
    let (base_url, rx, handle) = spawn_mock_server(6, |_, path, req| {
        if path == "/login/device/code" {
            return (
                200,
                r#"{"device_code":"dev123","user_code":"ABCD-1234","verification_uri":"https://github.com/login/device","expires_in":900,"interval":5}"#.to_string(),
            );
        }
        if req.contains("dev_pending") {
            return (200, r#"{"error":"authorization_pending"}"#.to_string());
        }
        if req.contains("dev_slow") {
            return (200, r#"{"error":"slow_down","interval":12}"#.to_string());
        }
        if req.contains("dev_expired") {
            return (200, r#"{"error":"expired_token"}"#.to_string());
        }
        if req.contains("dev_denied") {
            return (200, r#"{"error":"access_denied"}"#.to_string());
        }
        (200, r#"{"access_token":"gho_valid_tok","token_type":"bearer","scope":"repo"}"#.to_string())
    });

    let challenge = start_github_device_flow_at(&base_url, GITHUB_OAUTH_CLIENT_ID).unwrap();
    assert_eq!(challenge.device_code, "dev123");
    assert_eq!(challenge.user_code, "ABCD-1234");
    assert_eq!(challenge.interval, 5);

    assert_eq!(
        poll_github_device_token_at(&base_url, GITHUB_OAUTH_CLIENT_ID, "dev_pending").unwrap(),
        DevicePollOutcome::Pending
    );
    assert_eq!(
        poll_github_device_token_at(&base_url, GITHUB_OAUTH_CLIENT_ID, "dev_slow").unwrap(),
        DevicePollOutcome::SlowDown(12)
    );
    assert_eq!(
        poll_github_device_token_at(&base_url, GITHUB_OAUTH_CLIENT_ID, "dev_expired").unwrap(),
        DevicePollOutcome::Expired
    );
    assert_eq!(
        poll_github_device_token_at(&base_url, GITHUB_OAUTH_CLIENT_ID, "dev_denied").unwrap(),
        DevicePollOutcome::Denied
    );
    assert_eq!(
        poll_github_device_token_at(&base_url, GITHUB_OAUTH_CLIENT_ID, "dev_ok").unwrap(),
        DevicePollOutcome::Authorized("gho_valid_tok".to_string())
    );

    handle.join().unwrap();
    let reqs: Vec<_> = rx.try_iter().collect();
    assert!(reqs[0].1.contains(GITHUB_OAUTH_CLIENT_ID));
}
