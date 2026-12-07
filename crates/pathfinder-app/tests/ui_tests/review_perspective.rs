use super::common::prelude::*;

fn click_bounds_center(vcx: &mut VisualTestContext, selector: &'static str) {
    vcx.run_until_parked();
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });
    let pos = vcx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("missing debug_bounds for `{selector}`"))
        .center();
    vcx.simulate_event(MouseDownEvent {
        button: MouseButton::Left,
        position: pos,
        click_count: 1,
        ..Default::default()
    });
    vcx.simulate_event(MouseUpEvent {
        button: MouseButton::Left,
        position: pos,
        click_count: 1,
        ..Default::default()
    });
    vcx.run_until_parked();
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });
}

#[gpui_kit::test]
fn test_review_perspective_toolbar_order_full_width_changes_and_hidden_branches(
    cx: &mut TestAppContext,
) {
    let (repo_dir, repo) = create_temp_git_repo();
    fs::write(
        repo.root().join("src/main.rs"),
        "fn main() {\n    println!(\"review mode\");\n}\n",
    )
    .unwrap();
    let settings_dir = TempDir::new().unwrap();
    let settings_path = settings_dir.path().join("settings.json");

    cx.update(|cx| {
        gpui_kit::init(cx);
        pathfinder_app::actions::bind_shortcuts(cx);
    });
    let (app, vcx) = cx.add_window_view(|window, cx| {
        let mut settings = AppSettings::default();
        settings.updates.auto_check_on_startup = false;
        PathFinderApp::new(
            settings,
            settings_path,
            Some(repo_dir.path().to_path_buf()),
            window,
            cx,
        )
    });
    vcx.run_until_parked();
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });

    // 1. Toolbar switcher order: WorkingTree -> Review -> Workflow -> LogGraph
    let wt_btn = vcx.debug_bounds("persp-WorkingTree").unwrap();
    let rev_btn = vcx.debug_bounds("persp-Review").unwrap();
    let wf_btn = vcx.debug_bounds("persp-Workflow").unwrap();
    let lg_btn = vcx.debug_bounds("persp-LogGraph").unwrap();
    assert!(wt_btn.right() <= rev_btn.left() + px(4.0));
    assert!(rev_btn.right() <= wf_btn.left() + px(4.0));
    assert!(wf_btn.right() <= lg_btn.left() + px(4.0));

    // In Working Tree, Branches/Tags is visible and Changes sits between left & right sidebars
    assert!(vcx.debug_bounds("pane-branches").is_some());
    let wt_changes = vcx.debug_bounds("pane-changes").unwrap();

    // 2. Click Review button next to Working Tree
    click_bounds_center(vcx, "persp-Review");
    app.read_with(vcx, |a, _| {
        assert_eq!(a.perspective, Perspective::Review);
        assert!(!a.active_tab().unwrap().current_diffs.is_empty());
        assert!(!a.active_tab().unwrap().journal.is_empty());
    });

    // 3. Branches/Tags MUST be hidden in Review perspective
    assert!(
        vcx.debug_bounds("pane-branches").is_none(),
        "Branches/Tags pane must not appear in Review perspective"
    );

    // 4. Repositories (left), Files (center), and History/Stashes (right) stay in the top strip
    let repos = vcx
        .debug_bounds("pane-repositories")
        .expect("Repositories pane must be visible at top-left");
    let files = vcx
        .debug_bounds("pane-files")
        .expect("Files pane must be visible at top-center");
    let journal = vcx
        .debug_bounds("pane-journal")
        .expect("History/Stashes pane must be visible at top-right");
    let changes = vcx
        .debug_bounds("pane-changes")
        .expect("Changes pane must be visible across the bottom");

    assert!(repos.right() <= files.left() + px(12.0));
    assert!(files.right() <= journal.left() + px(12.0));
    assert!(repos.bottom() <= changes.top() + px(12.0));
    assert!(files.bottom() <= changes.top() + px(12.0));
    assert!(journal.bottom() <= changes.top() + px(12.0));

    // 5. Changes pane stretches full width edge-to-edge and occupies ~70% of vertical space (~30% top strip)
    assert!(changes.left() <= repos.left() + px(6.0));
    assert!(changes.right() >= journal.right() - px(6.0));
    assert!(
        changes.size.width >= wt_changes.size.width + px(170.0),
        "Review Changes width ({:?}) must span full window width vs Working Tree ({:?})",
        changes.size.width,
        wt_changes.size.width
    );
    let total_h = f32::from(files.size.height) + f32::from(changes.size.height);
    let files_ratio = f32::from(files.size.height) / total_h;
    let changes_ratio = f32::from(changes.size.height) / total_h;
    assert!(
        (0.24..=0.36).contains(&files_ratio) && (0.64..=0.76).contains(&changes_ratio),
        "Expected ~30%/70% vertical split in Review perspective, got files={files_ratio:.2}, changes={changes_ratio:.2}"
    );

    // 6. FocusFileFilter stays in Review rather than jumping back to WorkingTree
    vcx.update(|window, cx| {
        window.dispatch_action(Box::new(FocusFileFilter), cx);
    });
    app.read_with(vcx, |a, _| {
        assert_eq!(a.perspective, Perspective::Review);
    });
}
