use super::helpers::{draw, init_app};
use crate::foundation::Perspective;
use crate::git::{CommitOptions, GitRepository, SystemGitRunner};
use crate::review::{PullRequestLabel, PullRequestState, PullRequestSummary, ReviewProviderKind, ReviewTarget};
use crate::state::{ActiveSpecialView, ReviewBoardState, ToastKind};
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

#[gpui_kit::test]
fn review_board_reserves_bottom_notification_slot_only_on_pr_screens(cx: &mut TestAppContext) {
    let repo_dir = tempfile::TempDir::new().unwrap();
    let repo = GitRepository::init(repo_dir.path(), Some("main"), SystemGitRunner::default()).unwrap();
    repo.config_set_local("user.name", "Tester").unwrap();
    repo.config_set_local("user.email", "tester@pathfinder.dev").unwrap();
    std::fs::write(repo_dir.path().join("README.md"), "hello\n").unwrap();
    repo.stage_all().unwrap();
    repo.commit(&CommitOptions { message: "init".into(), ..Default::default() }).unwrap();
    repo.create_branch("feat/review", None, false).unwrap();

    let (_dir, _sp, app, vcx) = init_app(cx, Some(repo_dir.path().to_path_buf()), false);
    let target = ReviewTarget {
        provider: ReviewProviderKind::GitHub,
        host: "github.com".to_string(),
        api_base_url: "https://api.github.com".to_string(),
        owner: "octo".to_string(),
        repo: "repo".to_string(),
        project_path: "octo/repo".to_string(),
        remote_name: "origin".to_string(),
    };

    app.update_in(vcx, |a, w, cx| {
        a.open_review_board(true, w, cx);
        if let Some(tab) = a.active_tab_mut() {
            tab.special_view = ActiveSpecialView::ReviewBoard(Box::new(ReviewBoardState {
                target: Some(target.clone()),
                create_pr_repos: vec![target.clone()],
                create_pr_source_repo: "octo/repo".to_string(),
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

    let slot_idle = vcx.debug_bounds("rb-notification-slot").expect("reserved slot on New PR screen");
    assert!(slot_idle.size.height >= px(27.0) && slot_idle.size.height <= px(29.0));
    assert!(vcx.debug_bounds("bottom-notification-bar").is_none());
    let submit_before = vcx.debug_bounds("rb-create-submit").expect("submit button on New PR screen");
    assert!(submit_before.bottom() <= slot_idle.origin.y + px(1.0));

    app.update(vcx, |a, cx| a.notify_toast(ToastKind::Error, "Validation failed", cx));
    draw(vcx);

    let bar_create = vcx.debug_bounds("bottom-notification-bar").expect("notification bar in slot");
    let slot_toast = vcx.debug_bounds("rb-notification-slot").unwrap();
    let submit_after = vcx.debug_bounds("rb-create-submit").unwrap();
    assert_eq!(submit_after, submit_before);
    assert!(bar_create.origin.y >= slot_toast.origin.y - px(1.0));
    assert!(bar_create.bottom() <= slot_toast.bottom() + px(1.0));
    assert!(submit_after.bottom() <= bar_create.origin.y + px(1.0));

    app.update(vcx, |a, cx| {
        if let Some(tab) = a.active_tab_mut() {
            tab.special_view = ActiveSpecialView::ReviewBoard(Box::new(ReviewBoardState {
                target: Some(target.clone()),
                page: 1,
                has_next_page: true,
                total_pages: Some(2),
                total_count: Some(15),
                pull_requests: vec![sample_pr(42, "Improve review workflow", "feat/review")],
                selected_number: Some(42),
                ..ReviewBoardState::default()
            }));
        }
        cx.notify();
    });
    draw(vcx);

    let slot_list = vcx.debug_bounds("rb-notification-slot").expect("reserved slot on PR list screen");
    let pagination = vcx.debug_bounds("rb-pagination").expect("pagination bar on PR list screen");
    let bar_list = vcx.debug_bounds("bottom-notification-bar").expect("notification bar in PR list slot");
    assert!(pagination.bottom() <= slot_list.origin.y + px(1.0));
    assert!(bar_list.origin.y >= slot_list.origin.y - px(1.0));
    assert!(bar_list.bottom() <= slot_list.bottom() + px(1.0));

    app.update(vcx, |a, cx| {
        a.close_special_view(cx);
        a.set_perspective(Perspective::WorkingTree, cx);
    });
    draw(vcx);
    assert!(vcx.debug_bounds("rb-notification-slot").is_none());
    assert!(vcx.debug_bounds("bottom-notification-bar").is_some());
}
