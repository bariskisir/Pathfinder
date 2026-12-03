use super::common::prelude::*;
use pathfinder_app::state::{BlameHighlightMode, RepoSettingsTab};

fn click_sel(vcx: &mut VisualTestContext, sel: &'static str) {
    vcx.run_until_parked();
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });
    let pos = vcx
        .debug_bounds(sel)
        .unwrap_or_else(|| panic!("missing debug_bounds `{sel}`"))
        .center();
    vcx.simulate_mouse_move(pos, None, Default::default());
    vcx.simulate_click(pos, Default::default());
    vcx.run_until_parked();
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });
}

#[gpui_kit::test]
fn test_blame_commit_selector_and_tabbed_repo_settings(cx: &mut TestAppContext) {
    let (repo_dir, repo) = create_temp_git_repo();

    fs::write(repo.root().join("src/hist.rs"), "const V: u32 = 1;\n").unwrap();
    repo.stage_files(&["src/hist.rs".into()]).unwrap();
    let c1 = repo
        .commit(&CommitOptions {
            message: "hist v1".into(),
            ..Default::default()
        })
        .unwrap();

    fs::write(
        repo.root().join("src/hist.rs"),
        "const V: u32 = 2;\nconst EXTRA: u32 = 2;\n",
    )
    .unwrap();
    repo.stage_files(&["src/hist.rs".into()]).unwrap();
    let _c2 = repo
        .commit(&CommitOptions {
            message: "hist v2".into(),
            ..Default::default()
        })
        .unwrap();

    fs::write(
        repo.root().join("src/hist.rs"),
        "const V: u32 = 3;\nconst EXTRA: u32 = 2;\n",
    )
    .unwrap();
    repo.stage_files(&["src/hist.rs".into()]).unwrap();
    let _c3 = repo
        .commit(&CommitOptions {
            message: "hist v3".into(),
            ..Default::default()
        })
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

    // 1. Open Blame on `src/hist.rs` -> loads all 3 commits & bottom line history
    app.update(vcx, |a, cx| {
        a.open_blame(Some("src/hist.rs".into()), None, cx);
    });
    vcx.run_until_parked();
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });

    app.read_with(vcx, |a, _| match &a.active_tab().unwrap().special_view {
        ActiveSpecialView::Blame { file_commits, .. } => assert_eq!(file_commits.len(), 3),
        other => panic!("expected Blame, got {other:?}"),
    });
    assert!(vcx.debug_bounds("blame-commit-picker-toggle").is_some());
    assert!(vcx.debug_bounds("blame-line-history").is_some());

    // Open `View Commit` dropdown and pick commit #2 (oldest `c1`)
    click_sel(vcx, "blame-commit-picker-toggle");
    assert!(vcx.debug_bounds("blame-commit-picker-list").is_some());
    click_sel(vcx, "blame-commit-opt-2");
    app.read_with(vcx, |a, _| match &a.active_tab().unwrap().special_view {
        ActiveSpecialView::Blame {
            revision, lines, ..
        } => {
            assert_eq!(revision.as_deref(), Some(c1.as_str()));
            assert_eq!(lines.len(), 1);
            assert!(lines[0].content.contains("V: u32 = 1"));
        }
        other => panic!("expected Blame at c1, got {other:?}"),
    });

    // Highlight toggle works cleanly
    click_sel(vcx, "blame-hl-commit");
    app.read_with(vcx, |a, _| {
        assert_eq!(a.blame_highlight_mode, BlameHighlightMode::Commit);
    });
    click_sel(vcx, "bl-close");

    // 2. Open Tabbed Repository Settings and verify all 8 tabs + real `.git/config` persistence
    app.update_in(vcx, |a, w, cx| {
        a.open_repo_settings_modal(w, cx);
    });
    vcx.run_until_parked();
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });
    assert!(vcx.debug_bounds("repo-settings-modal").is_some());

    // Edit User tab
    app.update_in(vcx, |a, w, cx| {
        a.modal_input_1
            .update(cx, |s, cx| s.set_value("Repo Author", w, cx));
        a.modal_input_2
            .update(cx, |s, cx| s.set_value("repo@example.com", w, cx));
    });

    // Switch to Fetch and Pull tab -> select Rebase
    click_sel(vcx, "rs-tab-FetchPull");
    click_sel(vcx, "rs-pull-rebase");

    // Switch to Push tab -> select `on-demand`
    click_sel(vcx, "rs-tab-Push");
    click_sel(vcx, "rs-push-sub-first");

    // Switch to Credential Helper, Signing, Encoding, Tag-Grouping, RawConfig
    click_sel(vcx, "rs-tab-Credentials");
    click_sel(vcx, "rs-tab-Signing");
    click_sel(vcx, "rs-sign-all");
    click_sel(vcx, "rs-sign-fmt-ssh");

    click_sel(vcx, "rs-tab-Encoding");
    click_sel(vcx, "rs-eol-input");

    click_sel(vcx, "rs-tab-TagGrouping");
    click_sel(vcx, "rs-tab-RawConfig");
    app.read_with(vcx, |a, _| {
        assert_eq!(a.repo_settings_tab, RepoSettingsTab::RawConfig);
    });

    // Save via OK -> writes all changed keys to local `.git/config`
    click_sel(vcx, "rs-ok");
    app.read_with(vcx, |a, _| {
        assert_eq!(a.modal, ActiveModal::None);
    });
    assert_eq!(
        repo.config_get("user.name").unwrap().as_deref(),
        Some("Repo Author")
    );
    assert_eq!(
        repo.config_get("user.email").unwrap().as_deref(),
        Some("repo@example.com")
    );
    assert_eq!(
        repo.config_get("pull.rebase").unwrap().as_deref(),
        Some("true")
    );
    assert_eq!(
        repo.config_get("push.recurseSubmodules")
            .unwrap()
            .as_deref(),
        Some("on-demand")
    );
    assert_eq!(
        repo.config_get("commit.gpgSign").unwrap().as_deref(),
        Some("true")
    );
    assert_eq!(
        repo.config_get("gpg.format").unwrap().as_deref(),
        Some("ssh")
    );
    assert_eq!(
        repo.config_get("core.autocrlf").unwrap().as_deref(),
        Some("input")
    );
}
