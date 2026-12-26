use super::common::*;
use crate::git::{CommitEntry, FileDiff, GrepMatch, RebaseAction, RebaseTodoItem, ReflogEntry, StashEntry};
use crate::review::{PullRequestDetail, PullRequestFile, PullRequestState, PullRequestSummary};
use crate::state::{
    ActiveModal, ActiveSpecialView, FocusedPane, PathFinderApp, ReviewBoardState, ReviewDetailTab, RightLowerTab,
    SplitFocusArea,
};
use gpui_kit::{Bounds, Modifiers, Pixels, TestAppContext, VisualTestContext, px};
use std::path::PathBuf;
use std::rc::Rc;

fn assert_row_visible(
    vcx: &mut VisualTestContext,
    prefix: &str,
    idx: usize,
    container: Bounds<Pixels>,
    ctx: &str,
) {
    let sel: &'static str = Box::leak(format!("{prefix}-{idx}").into_boxed_str());
    let row = vcx.debug_bounds(sel).unwrap_or_else(|| panic!("{ctx}: expected `{sel}` rendered"));
    let ok = f32::from(row.top()) >= f32::from(container.top()) - 2.0
        && f32::from(row.bottom()) <= f32::from(container.bottom()) + 2.0;
    assert!(ok, "{ctx}: `{sel}` bounds {row:?} fell outside container {container:?}");
}

fn pagedown_and_assert(
    vcx: &mut VisualTestContext,
    box_sel: &'static str,
    row_prefix: &str,
    pages: usize,
    ctx: &str,
) -> Bounds<Pixels> {
    draw(vcx);
    let container = bounds_of(vcx, box_sel);
    for _ in 0..pages {
        vcx.simulate_keystrokes("pagedown");
    }
    draw(vcx);
    assert_row_visible(vcx, row_prefix, pages * 15, container, ctx);
    container
}

fn make_diff(i: usize) -> FileDiff {
    FileDiff {
        old_path: format!("src/cmp_{i:02}.rs"),
        new_path: format!("src/cmp_{i:02}.rs"),
        is_binary: false,
        is_new_file: false,
        is_deleted_file: false,
        is_renamed: false,
        old_mode: None,
        new_mode: None,
        hunks: Vec::new(),
        additions: 1,
        deletions: 0,
        truncated: false,
        total_lines: 1,
        new_file_lines: Some(1),
    }
}

fn make_pr_review_state() -> ReviewBoardState {
    let summary = PullRequestSummary {
        number: 7,
        title: "Large PR".into(),
        state: PullRequestState::Open,
        author: "tester".into(),
        source_branch: "feat".into(),
        source_owner: "tester".into(),
        head_repo_clone_url: None,
        is_fork: false,
        target_branch: "main".into(),
        web_url: String::new(),
        created_at: String::new(),
        updated_at: String::new(),
        draft: false,
        head_sha: "abc".into(),
        labels: Vec::new(),
        requested_reviewers: Vec::new(),
    };
    let files = (0..65)
        .map(|i| PullRequestFile {
            filename: format!("src/pr_file_{i:02}.rs"),
            previous_filename: None,
            status: "modified".into(),
            additions: 1,
            deletions: 0,
            changes: 1,
            patch: None,
            blob_url: None,
        })
        .collect();
    ReviewBoardState {
        pull_requests: vec![summary.clone()],
        selected_number: Some(7),
        detail_tab: ReviewDetailTab::Files,
        detail: Some(PullRequestDetail {
            summary,
            body: String::new(),
            mergeable: Some(true),
            mergeable_state: None,
            additions: 65,
            deletions: 0,
            changed_files: 65,
            commits_count: 1,
            merged_by: None,
            merged_at: None,
            comments: Vec::new(),
            review_comments: Vec::new(),
            reviews: Vec::new(),
            files,
            commits: Vec::new(),
            checks: Vec::new(),
        }),
        ..Default::default()
    }
}

#[gpui_kit::test]
fn test_all_special_views_stashes_repos_and_quick_find_keyboard_scroll(cx: &mut TestAppContext) {
    let (repo_dir, _repo) = create_repo_with_files(&["src/a.rs", "src/b.rs"]);
    let (_cfg, app, mut vcx) = init_app(cx, Some(repo_dir.path().to_path_buf()));

    let stashes: Vec<StashEntry> = (0..65)
        .map(|i| StashEntry {
            index: i,
            selector: format!("stash@{{{i}}}"),
            hash: format!("{i:040x}"),
            branch_hint: "main".into(),
            message: format!("WIP stash {i:02}"),
            date: "2026-12-26T10:00:00Z".into(),
        })
        .collect();
    app.update(&mut vcx, |a, cx| {
        let tab = a.active_tab_mut().unwrap();
        tab.stashes = Rc::new(stashes);
        tab.right_lower_tab = RightLowerTab::Stashes;
        tab.previewing_stash = Some("stash@{0}".into());
        a.focused_pane = FocusedPane::Journal;
        cx.notify();
    });
    let stash_box = pagedown_and_assert(&mut vcx, "rl-scroll", "st", 2, "stashes");
    vcx.simulate_keystrokes("down");
    draw(&mut vcx);
    assert_row_visible(&mut vcx, "st", 31, stash_box, "stashes down");
    app.read_with(&vcx, |a, _| {
        assert!(a.active_tab().unwrap().stashes_scroll_handle.base_handle().offset().y < px(0.0));
    });

    app.update(&mut vcx, |a, cx| {
        a.special_view_focus = SplitFocusArea::List;
        a.active_tab_mut().unwrap().special_view = ActiveSpecialView::CompareDiff {
            base_ref: "HEAD~1".into(),
            target_ref: "HEAD".into(),
            diffs: (0..65).map(make_diff).collect(),
            selected_file_idx: 0,
        };
        cx.notify();
    });
    let cmp_box = pagedown_and_assert(&mut vcx, "cmp-files", "cmp-f", 3, "compare");
    vcx.simulate_keystrokes("down");
    draw(&mut vcx);
    assert_row_visible(&mut vcx, "cmp-f", 46, cmp_box, "compare down");
    app.read_with(&vcx, |a, _| assert!(a.cmp_files_scroll.base_handle().offset().y < px(0.0)));

    let commits: Vec<CommitEntry> = (0..65)
        .map(|i| CommitEntry {
            hash: format!("{i:040x}"),
            short_hash: format!("{i:07x}"),
            parents: Vec::new(),
            author_name: "Tester".into(),
            author_email: "t@example.com".into(),
            author_timestamp: 1_700_000_000 + i as i64 * 60,
            subject: format!("commit history entry {i:02}"),
            body: String::new(),
            refs: Vec::new(),
            unpushed: false,
        })
        .collect();
    app.update(&mut vcx, |a, cx| {
        a.special_view_focus = SplitFocusArea::List;
        a.active_tab_mut().unwrap().special_view = ActiveSpecialView::FileHistory {
            path: "src/a.rs".into(),
            commits,
            selected_idx: Some(0),
            selected_diffs: Vec::new(),
        };
        cx.notify();
    });
    pagedown_and_assert(&mut vcx, "fh-list-scroll", "fh-row", 3, "file history");
    app.read_with(&vcx, |a, _| assert!(a.fh_list_scroll.offset().y < px(0.0)));

    let reflog: Vec<ReflogEntry> = (0..65)
        .map(|i| ReflogEntry {
            selector: format!("HEAD@{{{i}}}"),
            hash: format!("{i:040x}"),
            short_hash: format!("{i:07x}"),
            action: "commit".into(),
            message: format!("reflog message {i:02}"),
            date: "2026-12-26".into(),
        })
        .collect();
    app.update(&mut vcx, |a, cx| {
        a.active_tab_mut().unwrap().special_view =
            ActiveSpecialView::Reflog { entries: reflog, selected_idx: Some(0) };
        cx.notify();
    });
    pagedown_and_assert(&mut vcx, "reflog-scroll", "rf-row", 3, "reflog");
    app.read_with(&vcx, |a, _| assert!(a.reflog_scroll.offset().y < px(0.0)));

    let rebase: Vec<RebaseTodoItem> = (0..65)
        .map(|i| RebaseTodoItem {
            action: RebaseAction::Pick,
            hash: format!("{i:040x}"),
            short_hash: format!("{i:07x}"),
            subject: format!("rebase commit {i:02}"),
            new_message: None,
        })
        .collect();
    app.update(&mut vcx, |a, cx| {
        a.active_tab_mut().unwrap().special_view =
            ActiveSpecialView::InteractiveRebase { base_ref: "main".into(), items: rebase, selected_idx: Some(0) };
        cx.notify();
    });
    pagedown_and_assert(&mut vcx, "ir-scroll", "ir-row", 3, "interactive rebase");
    app.read_with(&vcx, |a, _| assert!(a.interactive_rebase_scroll.offset().y < px(0.0)));

    let grep: Vec<GrepMatch> = (0..65)
        .map(|i| GrepMatch {
            path: format!("src/match_{i:02}.rs"),
            line_number: (i + 1) as u32,
            line_text: format!("let value_{i:02} = {i};"),
        })
        .collect();
    app.update(&mut vcx, |a, cx| {
        a.active_tab_mut().unwrap().special_view = ActiveSpecialView::GrepSearch {
            query: "value".into(),
            case_insensitive: true,
            use_regex: false,
            matches: grep,
            selected_idx: Some(0),
        };
        cx.notify();
    });
    pagedown_and_assert(&mut vcx, "grep-scroll", "gr-row", 3, "grep");
    app.read_with(&vcx, |a, _| assert!(a.grep_scroll.offset().y < px(0.0)));

    app.update(&mut vcx, |a, cx| {
        a.special_view_focus = SplitFocusArea::Code;
        a.active_tab_mut().unwrap().special_view =
            ActiveSpecialView::ReviewBoard(Box::new(make_pr_review_state()));
        cx.notify();
    });
    draw(&mut vcx);
    click_selector(&mut vcx, "rb-file-0", Modifiers::default());
    pagedown_and_assert(&mut vcx, "rb-files-scroll", "rb-file", 3, "review board files");
    app.read_with(&vcx, |a, _| assert!(a.review_ui.files_scroll.base_handle().offset().y < px(0.0)));

    app.update(&mut vcx, |a, cx| {
        a.active_tab_mut().unwrap().special_view = ActiveSpecialView::None;
        for i in 0..50 {
            let p = PathBuf::from(format!("/virtual/repo_{i:02}"));
            a.settings.register_repo(p.clone());
            if i >= 15 {
                a.settings.assign_repo_group(&p, "Work");
            }
        }
        a.selected_repo_path = a.settings.ordered_repos().first().map(|r| r.path.clone());
        a.focused_pane = FocusedPane::Repositories;
        cx.notify();
    });
    pagedown_and_assert(&mut vcx, "repos-scroll", "repo-bm", 3, "repositories");
    app.read_with(&vcx, |a, _| assert!(a.repos_scroll.offset().y < px(0.0)));

    app.update_in(&mut vcx, PathFinderApp::open_command_palette);
    draw(&mut vcx);
    vcx.simulate_keystrokes("pagedown");
    vcx.simulate_keystrokes("down");
    draw(&mut vcx);
    app.read_with(&vcx, |a, _| {
        assert_eq!(a.modal, ActiveModal::CommandPalette);
        assert_eq!(a.quick_find_selected_idx, 16);
        assert!(a.quick_find_scroll.base_handle().offset().y < px(0.0));
    });
    vcx.simulate_keystrokes("home");
    draw(&mut vcx);
    app.read_with(&vcx, |a, _| {
        assert_eq!(a.quick_find_selected_idx, 0);
        assert_eq!(a.quick_find_scroll.base_handle().offset().y, px(0.0));
    });
}
