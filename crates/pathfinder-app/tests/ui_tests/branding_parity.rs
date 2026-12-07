use super::common::prelude::*;

#[gpui_kit::test]
fn test_brand_pathfinder_lowercase_f_across_ui_and_all_7_locales_plus_parity(
    cx: &mut TestAppContext,
) {
    // 1. Core APP_NAME & all 7 locales MUST use `Pathfinder` (lowercase `f`), NEVER `PathFinder`
    assert_eq!(APP_NAME, "Pathfinder");
    for locale in ["en", "tr", "de", "fr", "zh-CN", "ja", "es"] {
        let cat = Catalog::load_default(locale);
        assert_eq!(cat.active_code(), locale);
        assert!(
            !cat.t("welcome.subtitle").contains("PathFinder"),
            "Locale {locale} welcome.subtitle must not contain capital-F PathFinder"
        );
        assert!(
            !cat.t("about.subtitle").contains("PathFinder"),
            "Locale {locale} about.subtitle must not contain capital-F PathFinder"
        );
        assert!(
            cat.t("toolbar.apply_stash").trim() != "toolbar.apply_stash",
            "Locale {locale} must translate toolbar.apply_stash"
        );
    }

    let (repo_dir, repo) = create_temp_git_repo();
    fs::write(
        repo.root().join("src/main.rs"),
        "fn main() { /* dirty */ }\n",
    )
    .unwrap();

    let settings_dir = TempDir::new().unwrap();
    let settings_path = settings_dir.path().join("settings.json");

    cx.update(|cx| {
        gpui_kit::init(cx);
        pathfinder_app::actions::bind_shortcuts(cx);
    });
    let (app_entity, cx) = cx.add_window_view(|window, cx| {
        let mut settings = AppSettings::default();
        settings.updates.auto_check_on_startup = false;
        PathFinderApp::new(settings, settings_path, None, window, cx)
    });
    cx.run_until_parked();

    // 2. Welcome screen (0 tabs) + About dialog + Status bar render cleanly with `Pathfinder` title
    app_entity.update(cx, |app, cx| {
        while !app.tabs.is_empty() {
            app.close_tab(0, cx);
        }
    });
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    app_entity.read_with(cx, |app, _| {
        assert_eq!(
            app.formatted_window_title(),
            format!("Pathfinder v{APP_VERSION}")
        );
    });
    assert!(cx.debug_bounds("status-bar").is_some());

    app_entity.update(cx, |app, cx| {
        app.modal = ActiveModal::AboutDialog;
        cx.notify();
    });
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    assert!(cx.debug_bounds("abt-link-repo").is_some());
    app_entity.update(cx, |app, cx| {
        app.modal = ActiveModal::None;
        app.open_repository_path(repo_dir.path().to_path_buf(), cx)
            .unwrap();
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });

    // 3. Verify aligned toolbar button order (Pull | Fetch | Sync | Push ...)
    let ordered_tb = [
        "tb-pull",
        "tb-fetch",
        "tb-sync",
        "tb-push",
        "tb-commit",
        "tb-stage",
        "tb-index-editor",
        "tb-unstage",
        "tb-discard",
        "tb-stash",
        "tb-apply-stash",
        "tb-blame",
        "tb-branch",
        "tb-merge",
        "tb-rebase",
        "tb-refresh",
    ];
    let mut prev_x = -1.0f32;
    for id in ordered_tb {
        let b = cx
            .debug_bounds(id)
            .unwrap_or_else(|| panic!("Toolbar button `{id}` must render"));
        let x = f32::from(b.origin.x);
        assert!(
            x > prev_x,
            "Toolbar button `{id}` (x={x}) must appear to the right of previous button (prev_x={prev_x})"
        );
        prev_x = x;
    }

    // 4. File right-click context menu includes `ctx-f-cmp` (Compare File) at top
    app_entity.update(cx, |app, cx| {
        app.open_context_menu(
            ContextMenuTarget::File {
                path: "src/main.rs".into(),
                is_staged: false,
                is_unstaged: true,
                is_untracked: false,
                is_conflict: false,
            },
            point(px(160.0), px(160.0)),
            cx,
        );
    });
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    let cmp_item = cx
        .debug_bounds("ctx-f-cmp")
        .expect("File context menu must include Compare item (`ctx-f-cmp`)");
    cx.simulate_mouse_move(cmp_item.center(), None, Default::default());
    cx.simulate_click(cmp_item.center(), Default::default());
    cx.run_until_parked();
    app_entity.read_with(cx, |app, _| {
        assert!(matches!(
            app.active_tab().unwrap().special_view,
            ActiveSpecialView::FileCompare { .. }
        ));
    });
    app_entity.update(cx, pathfinder_app::state::PathFinderApp::close_special_view);

    // 5. Parity fix: `confirm_before_discard = false` discards immediately without opening confirm modal!
    app_entity.update(cx, |app, cx| {
        app.settings.confirm_before_discard = false;
        app.select_file("src/main.rs".into(), false, cx);
        app.confirm_discard_selected(cx);
    });
    cx.run_until_parked();
    app_entity.read_with(cx, |app, _| {
        assert_eq!(
            app.modal,
            ActiveModal::None,
            "confirm_before_discard = false must skip DiscardConfirm modal"
        );
        assert_eq!(
            app.active_tab().unwrap().status.unstaged_count(),
            0,
            "File change must be discarded immediately when confirm_before_discard is false"
        );
    });
}
