use super::common::prelude::*;
use pathfinder_git::{DiffScope, PushOptions};

fn draw(vcx: &mut VisualTestContext) {
    vcx.run_until_parked();
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });
}

#[gpui_kit::test]
fn test_unpushed_circles_ui_scale_slider_commit_details_controls_and_log_branch_checks(
    cx: &mut TestAppContext,
) {
    let (repo_dir, repo) = create_temp_git_repo();
    let bare_dir = TempDir::new().unwrap();
    let bare_init = std::process::Command::new("git")
        .args(["init", "--bare"])
        .current_dir(bare_dir.path())
        .status()
        .unwrap();
    assert!(bare_init.success());
    let bare_url = bare_dir.path().to_string_lossy().to_string();
    repo.add_remote("origin", &bare_url).unwrap();
    let cur_br = repo.status(false).unwrap().branch.display_name();
    repo.push(&PushOptions {
        remote: Some("origin".into()),
        refspec: Some(cur_br),
        set_upstream: true,
        ..Default::default()
    })
    .unwrap();

    // Add a new local-only (unpushed) commit with two changed regions far apart.
    let mut lines: Vec<String> = (1..=40).map(|i| format!("let line_{i} = {i};")).collect();
    lines[2] = "let line_3 = 300;".into();
    lines[35] = "let line_36 = 3600;".into();
    fs::write(repo.root().join("src/main.rs"), lines.join("\n") + "\n").unwrap();
    repo.stage_files(&["src/main.rs".into()]).unwrap();
    let unpushed_hash = repo
        .commit(&CommitOptions {
            message: "local unpushed commit".into(),
            ..Default::default()
        })
        .unwrap();

    // 1. Verify git engine flags ONLY the unpushed commit as `unpushed == true`.
    let (commits, _) = repo
        .log_page(
            &pathfinder_git::LogQuery {
                all_refs: true,
                ..Default::default()
            },
            20,
        )
        .unwrap();
    assert!(commits.len() >= 2);
    assert!(
        commits[0].unpushed,
        "Newest local-only commit must be marked unpushed"
    );
    assert!(
        !commits[1].unpushed,
        "Already-pushed parent commit must be marked pushed (solid circle)"
    );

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
    draw(vcx);

    // 2. Preferences -> UI Scale slider right under Theme: 75..=300, step 5, default 100%.
    app.update_in(vcx, |a, w, cx| {
        a.open_preferences_modal(PrefsTab::Appearance, w, cx);
    });
    draw(vcx);
    assert!(vcx.debug_bounds("pref-ui-scale-slider").is_some());
    assert!(vcx.debug_bounds("pref-ui-scale-value").is_some());
    app.read_with(vcx, |a, _| {
        assert_eq!(a.settings.normalized_ui_scale_percent(), 100);
    });
    let inc = vcx.debug_bounds("pr-scale-inc").expect("pr-scale-inc");
    vcx.simulate_click(inc.center(), Default::default());
    draw(vcx);
    app.read_with(vcx, |a, _| {
        assert_eq!(a.settings.normalized_ui_scale_percent(), 105);
    });
    app.update_in(vcx, |a, w, cx| {
        a.set_ui_scale_percent(50, Some(w), cx);
        assert_eq!(a.settings.normalized_ui_scale_percent(), 75);
        a.set_ui_scale_percent(400, Some(w), cx);
        assert_eq!(a.settings.normalized_ui_scale_percent(), 300);
        a.set_ui_scale_percent(125, Some(w), cx);
        assert_eq!(a.settings.normalized_ui_scale_percent(), 125);
        assert!((f32::from(w.rem_size()) - 20.0).abs() < 0.01);
        a.set_ui_scale_percent(100, Some(w), cx);
        a.modal = ActiveModal::None;
        cx.notify();
    });
    draw(vcx);

    // 3. Log Graph branch checkboxes in bottom-left Branches pane.
    app.update(vcx, |a, cx| a.set_perspective(Perspective::LogGraph, cx));
    draw(vcx);
    let chk = vcx.debug_bounds("lchk-local-0").expect("lchk-local-0");
    vcx.simulate_click(chk.center(), Default::default());
    draw(vcx);
    app.read_with(vcx, |a, _| {
        assert_eq!(a.active_tab().unwrap().log_checked_refs.len(), 1);
    });

    // 4. Commit Details: collapsed header chevron by default, diff controls (Compact/Full,
    //    U1/U3/U5/U10, Wrap, Ignore WS, Prev/Next Change), Overview Ruler, and double-click file!
    app.update(vcx, |a, cx| {
        a.inspect_commit_popup(unpushed_hash.clone(), cx);
    });
    draw(vcx);
    draw(vcx);
    app.read_with(vcx, |a, _| {
        assert!(
            !a.ci_meta_expanded,
            "Commit Details metadata card must start collapsed by default"
        );
    });
    let tog = vcx.debug_bounds("ci-meta-toggle").expect("ci-meta-toggle");
    vcx.simulate_click(tog.center(), Default::default());
    draw(vcx);
    app.read_with(vcx, |a, _| assert!(a.ci_meta_expanded));

    for sel in [
        "ci-prev-change",
        "ci-next-change",
        "ci-diff-mode",
        "ci-diff-compact",
        "ci-ctx-1",
        "ci-ctx-3",
        "ci-ctx-5",
        "ci-ctx-10",
        "ci-diff-wrap",
        "ci-diff-ws",
        "ci-overview-ruler",
    ] {
        assert!(
            vcx.debug_bounds(sel).is_some(),
            "Commit Details must render `{sel}`"
        );
    }

    let u10 = vcx.debug_bounds("ci-ctx-10").expect("ci-ctx-10");
    vcx.simulate_click(u10.center(), Default::default());
    draw(vcx);
    app.read_with(vcx, |a, _| assert_eq!(a.settings.diff_context_lines, 10));

    // Double-click first file in Commit Details -> opens full-screen File Compare,
    // and closing File Compare returns straight back to Commit Details!
    let f0 = vcx.debug_bounds("ci-f-0").expect("ci-f-0");
    simulate_double_click(vcx, f0.center());
    draw(vcx);
    draw(vcx);
    app.read_with(vcx, |a, _| {
        assert_eq!(a.modal, ActiveModal::None);
        assert!(matches!(
            a.active_tab().unwrap().special_view,
            ActiveSpecialView::FileCompare {
                scope: DiffScope::Commit(_),
                ..
            }
        ));
    });
    let fc_close = vcx.debug_bounds("fc-close").expect("fc-close");
    vcx.simulate_click(fc_close.center(), Default::default());
    draw(vcx);
    app.read_with(vcx, |a, _| {
        assert!(matches!(a.modal, ActiveModal::CommitInspector { .. }));
    });
}
