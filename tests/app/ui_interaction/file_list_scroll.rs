use super::common::*;
use crate::foundation::Perspective;
use crate::state::{ActiveModal, FilesStatusFilter, FocusedPane};
use gpui_kit::{Bounds, Modifiers, Pixels, TestAppContext, VisualTestContext, px};

fn row_within(row: Bounds<Pixels>, container: Bounds<Pixels>) -> bool {
    f32::from(row.top()) >= f32::from(container.top()) - 1.5
        && f32::from(row.bottom()) <= f32::from(container.bottom()) + 1.5
}

fn static_sel(prefix: &str, idx: usize) -> &'static str {
    Box::leak(format!("{prefix}-{idx}").into_boxed_str())
}

fn assert_row_visible(
    vcx: &mut VisualTestContext,
    prefix: &str,
    idx: usize,
    container: Bounds<Pixels>,
    ctx: &str,
) {
    let sel = static_sel(prefix, idx);
    let row = vcx.debug_bounds(sel).unwrap_or_else(|| panic!("{ctx}: expected `{sel}` rendered"));
    assert!(row_within(row, container), "{ctx}: `{sel}` bounds {row:?} fell outside container {container:?}");
}

fn step_keys(
    vcx: &mut VisualTestContext,
    key: &str,
    prefix: &str,
    indices: impl IntoIterator<Item = usize>,
    container: Bounds<Pixels>,
) {
    for idx in indices {
        vcx.simulate_keystrokes(key);
        draw(vcx);
        assert_row_visible(vcx, prefix, idx, container, key);
    }
}

#[gpui_kit::test]
fn test_keyboard_file_navigation_scrolls_selection_into_view(cx: &mut TestAppContext) {
    let names: Vec<String> = (0..60).map(|i| format!("src/file_{i:02}.rs")).collect();
    let refs: Vec<&str> = names.iter().map(String::as_str).collect();
    let (repo_dir, repo) = create_repo_with_files(&refs);
    for u in 0..6usize {
        std::fs::write(repo.root().join(format!("src/extra_{u:02}.rs")), format!("untracked {u}\n")).unwrap();
    }
    let (_cfg, app, mut vcx) = init_app(cx, Some(repo_dir.path().to_path_buf()));

    app.update(&mut vcx, |a, cx| {
        a.files_status_filter = FilesStatusFilter::Modified;
        cx.notify();
    });
    draw(&mut vcx);

    click_selector(&mut vcx, "file-row-0", Modifiers::default());
    app.read_with(&vcx, |a, _| assert_eq!(a.focused_pane, FocusedPane::Files));
    let wt_box = bounds_of(&mut vcx, "files-scroll-container");
    vcx.simulate_keystrokes("pagedown");
    draw(&mut vcx);
    assert_row_visible(&mut vcx, "file-row", 15, wt_box, "wt pagedown");
    step_keys(&mut vcx, "down", "file-row", 16..=21, wt_box);
    app.read_with(&vcx, |a, _| {
        let tab = a.active_tab().unwrap();
        assert!(tab.files_scroll_handle.base_handle().offset().y < px(0.0));
        assert_eq!(tab.selected_files, vec!["src/file_21.rs"]);
    });
    vcx.simulate_keystrokes("pageup");
    draw(&mut vcx);
    assert_row_visible(&mut vcx, "file-row", 6, wt_box, "wt pageup");
    step_keys(&mut vcx, "up", "file-row", (0..6).rev(), wt_box);
    app.read_with(&vcx, |a, _| {
        assert_eq!(a.active_tab().unwrap().selected_files, vec!["src/file_00.rs"]);
    });
    vcx.run_until_parked();
    let wt_top_gen = app.update(&mut vcx, |a, _| {
        a.active_tab_mut().unwrap().diff_cache.clear_all();
        a.diff_gen
    });
    vcx.simulate_keystrokes("up");
    vcx.simulate_keystrokes("up");
    app.read_with(&vcx, |a, _| {
        assert_eq!(a.diff_gen, wt_top_gen, "pressing up at top row must not reload working-tree diff");
        assert!(!a.active_tab().unwrap().diff_loading);
    });
    vcx.simulate_keystrokes("end");
    vcx.run_until_parked();
    draw(&mut vcx);
    assert_row_visible(&mut vcx, "file-row", 59, wt_box, "wt end");
    let wt_bot_gen = app.update(&mut vcx, |a, _| {
        a.active_tab_mut().unwrap().diff_cache.clear_all();
        a.diff_gen
    });
    vcx.simulate_keystrokes("down");
    vcx.simulate_keystrokes("down");
    app.read_with(&vcx, |a, _| {
        assert_eq!(a.diff_gen, wt_bot_gen, "pressing down at bottom row must not reload working-tree diff");
        assert!(!a.active_tab().unwrap().diff_loading);
    });

    app.update(&mut vcx, |a, cx| {
        a.set_perspective(Perspective::LogGraph, cx);
    });
    vcx.run_until_parked();
    draw(&mut vcx);
    click_selector(&mut vcx, "lg-row-1", Modifiers::default());
    vcx.run_until_parked();
    draw(&mut vcx);
    click_selector(&mut vcx, "lg-cf-0", Modifiers::default());
    app.read_with(&vcx, |a, _| assert_eq!(a.focused_pane, FocusedPane::CommitFiles));
    let lg_box = bounds_of(&mut vcx, "lg-commit-files");
    let lg_row0 = bounds_of(&mut vcx, "lg-cf-0");
    assert!(f32::from(lg_row0.size.height) >= 19.9);
    vcx.simulate_keystrokes("pagedown");
    vcx.simulate_keystrokes("pagedown");
    draw(&mut vcx);
    assert_row_visible(&mut vcx, "lg-cf", 30, lg_box, "lg pagedown");
    step_keys(&mut vcx, "down", "lg-cf", 31..=36, lg_box);
    app.read_with(&vcx, |a, _| {
        assert!(a.log_commit_files_scroll.base_handle().offset().y < px(0.0));
    });
    vcx.simulate_keystrokes("pageup");
    vcx.simulate_keystrokes("pageup");
    draw(&mut vcx);
    assert_row_visible(&mut vcx, "lg-cf", 6, lg_box, "lg pageup");
    step_keys(&mut vcx, "up", "lg-cf", (0..6).rev(), lg_box);
    vcx.run_until_parked();
    let lg_top_gen = app.update(&mut vcx, |a, _| {
        a.active_tab_mut().unwrap().diff_cache.clear_all();
        a.commit_file_gen
    });
    vcx.simulate_keystrokes("up");
    app.read_with(&vcx, |a, _| {
        assert_eq!(a.commit_file_gen, lg_top_gen, "pressing up at top commit file must not reload diff");
        assert!(!a.active_tab().unwrap().commit_diff_loading);
    });
    vcx.simulate_keystrokes("end");
    vcx.run_until_parked();
    let lg_bot_gen = app.update(&mut vcx, |a, _| {
        a.active_tab_mut().unwrap().diff_cache.clear_all();
        a.commit_file_gen
    });
    vcx.simulate_keystrokes("down");
    app.read_with(&vcx, |a, _| {
        assert_eq!(a.commit_file_gen, lg_bot_gen, "pressing down at last commit file must not reload diff");
        assert!(!a.active_tab().unwrap().commit_diff_loading);
    });

    double_click_selector(&mut vcx, "lg-row-1");
    vcx.run_until_parked();
    draw(&mut vcx);
    app.read_with(&vcx, |a, _| {
        assert!(matches!(a.modal, ActiveModal::CommitInspector { .. }));
    });
    let ci_box = bounds_of(&mut vcx, "ci-files");
    vcx.simulate_keystrokes("pagedown");
    vcx.simulate_keystrokes("pagedown");
    vcx.simulate_keystrokes("pagedown");
    draw(&mut vcx);
    assert_row_visible(&mut vcx, "ci-f", 45, ci_box, "ci pagedown");
    step_keys(&mut vcx, "down", "ci-f", 46..=51, ci_box);
    app.read_with(&vcx, |a, _| {
        assert!(
            a.commit_inspector_files_scroll.base_handle().offset().y < px(0.0),
            "CommitInspector file list must scroll when keyboard selection moves past bottom"
        );
    });
    vcx.simulate_keystrokes("pageup");
    vcx.simulate_keystrokes("pageup");
    vcx.simulate_keystrokes("pageup");
    draw(&mut vcx);
    assert_row_visible(&mut vcx, "ci-f", 6, ci_box, "ci pageup");
    step_keys(&mut vcx, "up", "ci-f", (0..6).rev(), ci_box);
    vcx.run_until_parked();
    let ci_top_gen = app.update(&mut vcx, |a, _| {
        a.active_tab_mut().unwrap().diff_cache.clear_all();
        a.commit_file_gen
    });
    vcx.simulate_keystrokes("up");
    app.read_with(&vcx, |a, _| {
        assert_eq!(a.commit_file_gen, ci_top_gen, "pressing up at top inspector file must not reload diff");
        assert!(!a.active_tab().unwrap().commit_diff_loading);
    });
    vcx.simulate_keystrokes("end");
    vcx.run_until_parked();
    let ci_bot_gen = app.update(&mut vcx, |a, _| {
        a.active_tab_mut().unwrap().diff_cache.clear_all();
        a.commit_file_gen
    });
    vcx.simulate_keystrokes("down");
    app.read_with(&vcx, |a, _| {
        assert_eq!(a.commit_file_gen, ci_bot_gen, "pressing down at last inspector file must not reload diff");
        assert!(!a.active_tab().unwrap().commit_diff_loading);
    });
    vcx.simulate_keystrokes("escape");
    draw(&mut vcx);

    app.update(&mut vcx, |a, cx| {
        a.set_perspective(Perspective::Workflow, cx);
    });
    vcx.run_until_parked();
    draw(&mut vcx);
    click_selector(&mut vcx, "wf-row-0", Modifiers::default());
    click_selector(&mut vcx, "wf-row-1", Modifiers::default());
    vcx.run_until_parked();
    draw(&mut vcx);
    click_selector(&mut vcx, "wf-cf-0", Modifiers::default());
    app.read_with(&vcx, |a, _| assert_eq!(a.focused_pane, FocusedPane::CommitFiles));
    let wf_box = bounds_of(&mut vcx, "wf-cfiles-scroll");
    vcx.simulate_keystrokes("pagedown");
    vcx.simulate_keystrokes("pagedown");
    vcx.simulate_keystrokes("pagedown");
    draw(&mut vcx);
    assert_row_visible(&mut vcx, "wf-cf", 45, wf_box, "wf pagedown");
    step_keys(&mut vcx, "down", "wf-cf", 46..=51, wf_box);
    app.read_with(&vcx, |a, _| {
        assert!(a.wf_commit_files_scroll.base_handle().offset().y < px(0.0));
    });
    vcx.simulate_keystrokes("pageup");
    vcx.simulate_keystrokes("pageup");
    vcx.simulate_keystrokes("pageup");
    draw(&mut vcx);
    assert_row_visible(&mut vcx, "wf-cf", 6, wf_box, "wf pageup");
    step_keys(&mut vcx, "up", "wf-cf", (0..6).rev(), wf_box);
}

#[gpui_kit::test]
fn test_detached_commit_inspector_keyboard_scroll(cx: &mut TestAppContext) {
    let names: Vec<String> =
        (0..45).map(|i| format!("src/nested/module_{i:02}/file_long_name_{i:02}.rs")).collect();
    let refs: Vec<&str> = names.iter().map(String::as_str).collect();
    let (repo_dir, _repo) = create_repo_with_files(&refs);
    let (_cfg, app, mut vcx) = init_app(cx, Some(repo_dir.path().to_path_buf()));

    app.update(&mut vcx, |a, cx| {
        a.set_detached_detail_windows(true);
        a.ci_show_file_paths = true;
        let h = a.active_tab().unwrap().journal.last().unwrap().commit.hash.clone();
        a.inspect_commit_popup(h, cx);
    });
    vcx.run_until_parked();
    draw(&mut vcx);
    vcx.run_until_parked();
    draw(&mut vcx);

    let inspector_win = vcx.update(|_, cx| cx.windows().into_iter().nth(1).expect("detached inspector window"));
    let mut ivcx = VisualTestContext::from_window(inspector_win, cx);
    draw(&mut ivcx);
    ivcx.run_until_parked();
    draw(&mut ivcx);

    let ci_box = bounds_of(&mut ivcx, "ci-files");
    step_keys(&mut ivcx, "down", "ci-f", 1..=35, ci_box);
    app.read_with(&ivcx, |a, _| {
        assert!(
            a.commit_inspector_files_scroll.base_handle().offset().y < px(0.0),
            "detached CommitInspector file list must scroll down row-by-row"
        );
    });
    step_keys(&mut ivcx, "up", "ci-f", (0..35).rev(), ci_box);
    app.read_with(&ivcx, |a, _| {
        assert_eq!(
            a.commit_inspector_files_scroll.base_handle().offset().y,
            px(0.0),
            "detached CommitInspector file list must return to y=0 at row 0"
        );
    });
}
