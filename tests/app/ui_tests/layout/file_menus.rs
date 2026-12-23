use super::*;

#[gpui_kit::test]
fn test_working_tree_file_context_menu_layout_and_resolve_submenu(cx: &mut TestAppContext) {
    let (repo_dir, _repo) = create_temp_git_repo();
    let (app_entity, vcx, _settings_dir) = init_parity_app(cx, &repo_dir);

    vcx.update(|_window, cx| {
        app_entity.update(cx, |app, cx| {
            app.open_context_menu(
                ContextMenuTarget::File {
                    path: "src/main.rs".into(),
                    is_staged: true,
                    is_unstaged: false,
                    is_untracked: false,
                    is_conflict: false,
                },
                point(px(24.0), px(12.0)),
                cx,
            );
        });
    });
    vcx.update(|window, cx| window.draw(cx).clear(cx));

    let ordered_ids = [
        "ctx-f-open",
        "ctx-f-exp",
        "ctx-f-edit",
        "ctx-f-vscode",
        "ctx-f-cmp",
        "ctx-f-hist",
        "ctx-f-blm",
        "ctx-f-investigate",
        "ctx-f-cmt",
        "ctx-f-stg",
        "ctx-f-ustg",
        "ctx-f-idx",
        "ctx-f-ign",
        "ctx-f-stash",
        "ctx-f-ren",
        "ctx-f-cs",
        "ctx-f-resolve",
        "ctx-f-disc",
        "ctx-f-rmc",
        "ctx-f-del",
        "ctx-f-cname",
        "ctx-f-cfull",
        "ctx-f-crel",
        "ctx-f-sel-dir",
        "ctx-f-sel-root",
    ];
    let mut prev_y = -1.0_f32;
    for sel in ordered_ids {
        let bounds = vcx.debug_bounds(sel).unwrap_or_else(|| panic!("expected `{sel}` in file context menu"));
        let y = f32::from(bounds.origin.y);
        assert!(y > prev_y, "expected `{sel}` (y={y}) below previous item (y={prev_y})");
        prev_y = y;
    }

    let resolve_bounds = vcx.debug_bounds("ctx-f-resolve").unwrap();
    vcx.simulate_mouse_move(resolve_bounds.center(), None, Default::default());
    vcx.simulate_click(resolve_bounds.center(), Default::default());
    vcx.update(|window, cx| window.draw(cx).clear(cx));

    assert!(
        vcx.debug_bounds("ctx-sub-f-resolve").is_some(),
        "clicking `ctx-f-resolve` must open `ctx-sub-f-resolve` flyout"
    );
}

#[gpui_kit::test]
fn test_log_graph_file_context_menu_layout(cx: &mut TestAppContext) {
    let (repo_dir, _repo) = create_temp_git_repo();
    let (app_entity, vcx, _settings_dir) = init_parity_app(cx, &repo_dir);

    vcx.update(|_window, cx| {
        app_entity.update(cx, |app, cx| {
            app.set_perspective(crate::foundation::Perspective::LogGraph, cx);
            app.open_context_menu(
                ContextMenuTarget::CommitFile {
                    commit_hash: "HEAD".into(),
                    path: "src/main.rs".into(),
                    file_idx: 0,
                },
                point(px(24.0), px(12.0)),
                cx,
            );
        });
    });
    vcx.update(|window, cx| window.draw(cx).clear(cx));

    let ordered_ids = [
        "ctx-f-open",
        "ctx-f-exp",
        "ctx-f-edit",
        "ctx-f-vscode",
        "ctx-f-edit-file",
        "ctx-f-cmp",
        "ctx-f-hist",
        "ctx-f-blm",
        "ctx-f-investigate",
        "ctx-f-cmt",
        "ctx-f-stg",
        "ctx-f-ustg",
        "ctx-f-idx",
        "ctx-f-ign",
        "ctx-f-stash",
        "ctx-f-ren",
        "ctx-f-cs",
        "ctx-f-resolve",
        "ctx-f-toggle-assume",
        "ctx-f-toggle-skip",
        "ctx-f-disc",
        "ctx-f-rmc",
        "ctx-f-del",
        "ctx-f-cname",
        "ctx-f-cfull",
        "ctx-f-crel",
    ];
    let mut prev_y = -1.0_f32;
    for sel in ordered_ids {
        let bounds =
            vcx.debug_bounds(sel).unwrap_or_else(|| panic!("expected `{sel}` in Log Graph file context menu"));
        let y = f32::from(bounds.origin.y);
        assert!(y > prev_y, "expected `{sel}` (y={y}) below previous item (y={prev_y})");
        prev_y = y;
    }
    assert!(
        vcx.debug_bounds("ctx-f-sel-dir").is_none(),
        "Log Graph file context menu must not show Select Directory"
    );
    assert!(
        vcx.debug_bounds("ctx-f-sel-root").is_none(),
        "Log Graph file context menu must not show Select Repository Root"
    );
}

#[gpui_kit::test]
fn menu_priority_follows_the_open_context(cx: &mut TestAppContext) {
    let (repo_dir, _repo) = create_temp_git_repo();
    let path = "src/main.rs";
    fs::write(repo_dir.path().join(path), "fn main() { println!(\"changed\"); }").unwrap();
    let (entity, view, _settings) = init_parity_app(cx, &repo_dir);
    let shortcut = if cfg!(target_os = "macos") { "cmd-shift-l" } else { "ctrl-shift-l" };
    view.update(|window, cx| {
        entity.update(cx, |app, cx| {
            app.select_file(path.into(), false, cx);
            app.open_context_menu(
                ContextMenuTarget::File {
                    path: path.into(),
                    is_staged: false,
                    is_unstaged: true,
                    is_untracked: false,
                    is_conflict: false,
                },
                point(px(24.0), px(12.0)),
                cx,
            );
        });
        window.draw(cx).clear(cx);
    });
    view.simulate_keystrokes(shortcut);
    view.run_until_parked();
    view.update(|window, cx| {
        entity.update(cx, |app, cx| {
            assert!(app.context_menu.is_none());
            assert!(matches!(app.active_tab().unwrap().special_view, ActiveSpecialView::Blame { .. }));
            app.close_special_view(cx);
            app.select_file(path.into(), false, cx);
        });
        window.draw(cx).clear(cx);
    });
    view.simulate_keystrokes(shortcut);
    view.run_until_parked();
    view.update(|_, cx| {
        assert!(matches!(
            entity.read(cx).active_tab().unwrap().special_view,
            ActiveSpecialView::FileHistory { .. }
        ));
    });
}
