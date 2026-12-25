use super::helpers::{click_selector, draw, init_app};
use crate::git::{CommitOptions, GitRepository, SystemGitRunner};
use crate::review::{
    PullRequestCommit, PullRequestDetail, PullRequestFile, PullRequestLabel, PullRequestState, PullRequestSummary,
    ReviewCheckRun, ReviewComment, ReviewEntry, ReviewProviderKind, ReviewTarget,
};
use crate::state::{ActiveModal, ActiveSpecialView, ReviewBoardState};
use gpui_kit::{TestAppContext, px};

fn sample_pr(number: u64, title: &str, branch: &str) -> PullRequestSummary {
    PullRequestSummary {
        number,
        title: title.to_string(),
        state: PullRequestState::Open,
        author: "alice".to_string(),
        source_branch: branch.to_string(),
        source_owner: "alice".to_string(),
        head_repo_clone_url: None,
        is_fork: false,
        target_branch: "main".to_string(),
        web_url: format!("https://github.com/octo/repo/pull/{number}"),
        created_at: "2026-01-01".to_string(),
        updated_at: "2026-01-02".to_string(),
        draft: false,
        head_sha: "abc1234".to_string(),
        labels: vec![PullRequestLabel { name: "enhancement".to_string(), color: "0969da".to_string() }],
        requested_reviewers: Vec::new(),
    }
}

fn sample_detail() -> PullRequestDetail {
    PullRequestDetail {
        summary: sample_pr(42, "Improve review workflow", "feat/review"),
        body: "Adds keyboard and inline diff review tools.".to_string(),
        mergeable: Some(true),
        mergeable_state: Some("clean".to_string()),
        additions: 4,
        deletions: 1,
        changed_files: 1,
        commits_count: 1,
        merged_by: None,
        merged_at: None,
        comments: vec![ReviewComment {
            id: 1,
            author: "bob".to_string(),
            body: "Nice improvement".to_string(),
            created_at: "2026-01-02".to_string(),
            path: None,
            line: None,
            side: None,
            diff_hunk: None,
            in_reply_to_id: None,
            html_url: None,
        }],
        review_comments: vec![ReviewComment {
            id: 2,
            author: "carol".to_string(),
            body: "Consider a helper here".to_string(),
            created_at: "2026-01-02".to_string(),
            path: Some("src/main.rs".to_string()),
            line: Some(1),
            side: Some("RIGHT".to_string()),
            diff_hunk: None,
            in_reply_to_id: None,
            html_url: None,
        }],
        reviews: vec![ReviewEntry {
            id: 3,
            author: "bob".to_string(),
            state: "APPROVED".to_string(),
            body: "Ship it".to_string(),
            submitted_at: "2026-01-02".to_string(),
            html_url: None,
        }],
        files: vec![PullRequestFile {
            filename: "src/main.rs".to_string(),
            previous_filename: None,
            status: "modified".to_string(),
            additions: 1,
            deletions: 1,
            changes: 2,
            patch: Some("@@ -1,2 +1,2 @@\n-fn old() {}\n+fn new() {}\n line2".to_string()),
            blob_url: None,
        }],
        commits: vec![PullRequestCommit {
            sha: "abc1234deadbeef".to_string(),
            short_sha: "abc1234".to_string(),
            subject: "Refactor entry point".to_string(),
            author: "alice".to_string(),
            date: "2026-01-01".to_string(),
            html_url: None,
        }],
        checks: vec![ReviewCheckRun {
            name: "ci/build".to_string(),
            status: "completed".to_string(),
            conclusion: Some("success".to_string()),
            html_url: Some("https://github.com/octo/repo/runs/1".to_string()),
            app_name: Some("GitHub Actions".to_string()),
        }],
    }
}

#[gpui_kit::test]
fn review_menu_providers_config_modal_and_board_tabs_work(cx: &mut TestAppContext) {
    let repo_dir = tempfile::TempDir::new().unwrap();
    let repo = GitRepository::init(repo_dir.path(), Some("main"), SystemGitRunner::default()).unwrap();
    repo.config_set_local("user.name", "Tester").unwrap();
    repo.config_set_local("user.email", "tester@pathfinder.dev").unwrap();
    std::fs::write(repo_dir.path().join("src/main.rs"), "fn old() {}\n")
        .or_else(|_| {
            std::fs::create_dir_all(repo_dir.path().join("src"))?;
            std::fs::write(repo_dir.path().join("src/main.rs"), "fn old() {}\n")
        })
        .unwrap();
    repo.stage_all().unwrap();
    repo.commit(&CommitOptions { message: "init".into(), ..Default::default() }).unwrap();
    repo.create_branch("feat/review", None, false).unwrap();
    let (_dir, _sp, app, vcx) = init_app(cx, Some(repo_dir.path().to_path_buf()), false);

    let tools_b = vcx.debug_bounds("menu-btn-Tools").expect("Tools menu button");
    let review_b = vcx.debug_bounds("menu-btn-Review").expect("Review menu button");
    let window_b = vcx.debug_bounds("menu-btn-Window").expect("Window menu button");
    assert!(review_b.left() >= tools_b.right() - px(1.0));
    assert!(window_b.left() >= review_b.right() - px(1.0));

    click_selector(vcx, "menu-btn-Review");
    assert!(vcx.debug_bounds("mi-rev-prs").is_some());
    assert!(vcx.debug_bounds("mi-rev-create").is_some());
    assert!(vcx.debug_bounds("mi-rev-configure").is_some());
    assert!(vcx.debug_bounds("mi-sub-rev-github").is_none());

    click_selector(vcx, "mi-rev-prs");
    click_selector(vcx, "mi-rev-create");
    app.read_with(vcx, |a, _| {
        assert!(matches!(a.active_tab().unwrap().special_view, ActiveSpecialView::None));
    });

    click_selector(vcx, "mi-rev-configure");
    draw(vcx);

    app.read_with(vcx, |a, _| {
        assert!(matches!(a.modal, ActiveModal::ReviewConfigure { provider: ReviewProviderKind::GitHub, .. }));
    });
    assert!(vcx.debug_bounds("rev-cfg-gh").is_some());
    assert!(vcx.debug_bounds("rev-cfg-bb").is_some());
    assert!(vcx.debug_bounds("rev-cfg-gl").is_some());
    assert!(vcx.debug_bounds("rev-cfg-oauth-start").is_some());
    assert!(vcx.debug_bounds("rev-cfg-clear").is_none());
    assert!(vcx.debug_bounds("rev-cfg-test").is_none());
    assert!(vcx.debug_bounds("rev-cfg-manual-toggle").is_none());
    assert!(vcx.debug_bounds("rev-cfg-token-input").is_none());

    click_selector(vcx, "rev-cfg-cancel");

    app.update(vcx, |a, cx| {
        a.review_ui.has_any_auth = true;
        cx.notify();
    });
    click_selector(vcx, "menu-btn-Review");
    click_selector(vcx, "mi-rev-configure");
    draw(vcx);
    assert!(vcx.debug_bounds("rev-cfg-clear").is_some());
    assert!(vcx.debug_bounds("rev-cfg-oauth-start").is_none());
    assert!(vcx.debug_bounds("rev-cfg-test").is_none());
    assert!(vcx.debug_bounds("rev-cfg-manual-toggle").is_none());
    click_selector(vcx, "rev-cfg-cancel");

    app.update_in(vcx, |a, w, cx| {
        a.open_review_board(true, w, cx);
        if let Some(tab) = a.active_tab_mut() {
            let src_t = ReviewTarget {
                provider: ReviewProviderKind::GitHub,
                host: "github.com".to_string(),
                api_base_url: "https://api.github.com".to_string(),
                owner: "myuser".to_string(),
                repo: "repo".to_string(),
                project_path: "myuser/repo".to_string(),
                remote_name: "origin".to_string(),
            };
            let dst_t = ReviewTarget {
                provider: ReviewProviderKind::GitHub,
                host: "github.com".to_string(),
                api_base_url: "https://api.github.com".to_string(),
                owner: "octo".to_string(),
                repo: "repo".to_string(),
                project_path: "octo/repo".to_string(),
                remote_name: "upstream".to_string(),
            };
            tab.special_view = ActiveSpecialView::ReviewBoard(Box::new(ReviewBoardState {
                target: Some(dst_t.clone()),
                create_pr_repos: vec![src_t, dst_t],
                create_pr_source_repo: "myuser/repo".to_string(),
                create_pr_target_repo: "octo/repo".to_string(),
                creating_pr: true,
                create_pr_source: "feat/review".to_string(),
                create_pr_target: "main".to_string(),
                ..ReviewBoardState::default()
            }));
        }
        cx.notify();
    });
    draw(vcx);
    assert!(vcx.debug_bounds("rb-create-form").is_some());
    assert!(vcx.debug_bounds("rb-create-src-repo-btn").is_some());
    assert!(vcx.debug_bounds("rb-create-dst-repo-btn").is_some());
    assert!(vcx.debug_bounds("rb-create-src-btn").is_some());
    assert!(vcx.debug_bounds("rb-create-dst-btn").is_some());
    assert!(vcx.debug_bounds("rb-create-direction").is_some());
    click_selector(vcx, "rb-create-src-repo-btn");
    click_selector(vcx, "rb-src-repo-opt-0");
    click_selector(vcx, "rb-create-dst-repo-btn");
    click_selector(vcx, "rb-dst-repo-opt-1");
    click_selector(vcx, "rb-create-src-btn");
    click_selector(vcx, "rb-src-opt-0");
    click_selector(vcx, "rb-create-dst-btn");
    click_selector(vcx, "rb-dst-opt-0");

    app.update(vcx, |a, cx| {
        if let Some(tab) = a.active_tab_mut() {
            tab.special_view = ActiveSpecialView::ReviewBoard(Box::new(ReviewBoardState {
                target: Some(ReviewTarget {
                    provider: ReviewProviderKind::GitHub,
                    host: "github.com".to_string(),
                    api_base_url: "https://api.github.com".to_string(),
                    owner: "octo".to_string(),
                    repo: "repo".to_string(),
                    project_path: "octo/repo".to_string(),
                    remote_name: "origin".to_string(),
                }),
                page: 1,
                has_next_page: true,
                total_pages: Some(3),
                total_count: Some(25),
                pull_requests: vec![
                    sample_pr(42, "Improve review workflow", "feat/review"),
                    sample_pr(43, "Fix parser edge case", "fix/parser"),
                ],
                selected_number: Some(42),
                detail: Some(sample_detail()),
                ..ReviewBoardState::default()
            }));
        }
        cx.notify();
    });
    draw(vcx);

    assert!(vcx.debug_bounds("rb-configure").is_none());
    assert!(vcx.debug_bounds("rb-close").is_none());
    assert!(vcx.debug_bounds("rb-copy-url").is_none());
    assert!(vcx.debug_bounds("rb-pagination").is_some());
    assert!(vcx.debug_bounds("rb-page-prev").is_some());
    assert!(vcx.debug_bounds("rb-page-next").is_some());
    assert!(vcx.debug_bounds("rb-pr-42").is_some());
    assert!(vcx.debug_bounds("rb-pr-43").is_some());
    assert!(vcx.debug_bounds("rb-test-local").is_some());
    assert!(vcx.debug_bounds("rb-test-worktree").is_some());
    assert!(vcx.debug_bounds("rb-merge-toggle").is_some());

    app.update_in(vcx, |a, w, cx| {
        a.review_ui.search_input.update(cx, |s, cx| s.set_value("#42", w, cx));
        cx.notify();
    });
    draw(vcx);
    assert!(vcx.debug_bounds("rb-pr-42").is_some());
    assert!(vcx.debug_bounds("rb-pr-43").is_none());

    click_selector(vcx, "rb-merge-toggle");
    assert!(vcx.debug_bounds("rb-merge-panel").is_some());

    click_selector(vcx, "rb-tab-files");
    assert!(vcx.debug_bounds("rb-file-0").is_some());
    assert!(vcx.debug_bounds("rb-diff-unified").is_some());
    assert!(vcx.debug_bounds("rb-diff-split").is_some());
    assert!(vcx.debug_bounds("rb-diff-wrap").is_some());
    click_selector(vcx, "rb-add-inline-btn");
    assert!(vcx.debug_bounds("rb-inline-composer").is_some());

    click_selector(vcx, "rb-tab-commits");
    assert!(vcx.debug_bounds("rb-cmt-0").is_some());

    click_selector(vcx, "rb-tab-checks");
    assert!(vcx.debug_bounds("rb-chk-0").is_some());

    click_selector(vcx, "rb-new-pr");
    assert!(vcx.debug_bounds("rb-create-form").is_some());

    app.update(vcx, |a, cx| {
        if let Some(tab) = a.active_tab_mut() {
            if let ActiveSpecialView::ReviewBoard(st) = &mut tab.special_view {
                st.creating_pr = false;
                st.loading = true;
                st.detail_loading = true;
            }
            tab.diff_loading = true;
        }
        cx.notify();
    });
    draw(vcx);
    assert!(vcx.debug_bounds("rb-list-loading").is_some());
    assert!(vcx.debug_bounds("rb-detail-loading").is_some());

    app.update(vcx, |a, cx| {
        a.close_special_view(cx);
        a.set_perspective(crate::foundation::Perspective::WorkingTree, cx);
    });
    draw(vcx);
    app.update(vcx, |a, cx| {
        if let Some(tab) = a.active_tab_mut() {
            tab.diff_loading = true;
        }
        cx.notify();
    });
    vcx.update(|w, cx| w.draw(cx).clear(cx));
    assert!(vcx.debug_bounds("changes-diff-loading").is_some());
}
