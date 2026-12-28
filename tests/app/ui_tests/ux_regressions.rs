use super::common::prelude::*;
fn draw(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    cx.update(|w, cx| w.draw(cx).clear(cx));
}
fn click(cx: &mut VisualTestContext, id: &'static str) {
    let pos = cx.debug_bounds(id).unwrap_or_else(|| panic!("{id}")).center();
    cx.simulate_click(pos, Default::default());
    draw(cx);
}
#[gpui_kit::test]
fn ux_layout_cancel_and_disabled_branch(cx: &mut TestAppContext) {
    let d = TempDir::new().unwrap();
    let path = d.path().join("preferences.json");
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::actions::bind_shortcuts(cx);
    });
    let (app, v) = cx.add_window_view(|w, cx| {
        let mut s = AppSettings::default();
        s.updates.auto_check_on_startup = false;
        s.language = "tr".into();
        PathFinderApp::new(s, path.clone(), None, w, cx)
    });
    let mut scrolled_toolbar = false;
    for (width, height, scale) in [
        (960., 600., 100),
        (1260., 780., 100),
        (1260., 780., 150),
        (1260., 780., 200),
        (1920., 1080., 200),
        (1260., 780., 300),
    ] {
        v.simulate_resize(gpui_kit::size(px(width), px(height)));
        app.update_in(v, |a, w, cx| a.set_ui_scale_percent(scale, Some(w), cx));
        draw(v);
        for id in ["menu-btn-Help", "toolbar-actions", "persp-WorkingTree", "persp-LogGraph", "persp-Agents"] {
            let b = v.debug_bounds(id).unwrap_or_else(|| panic!("missing {id}"));
            assert!(
                f32::from(b.left()) >= 0. && f32::from(b.right()) <= width + 1. && f32::from(b.size.width) > 0.,
                "{id} at {width}/{scale}: {b:?}"
            );
        }
        let scroll = app.read_with(v, |a, _| a.toolbar_scroll.clone());
        scroll.set_offset(point(px(-10000.), px(0.)));
        draw(v);
        let area = v.debug_bounds("toolbar-actions").unwrap();
        let end = v.debug_bounds("tb-refresh").unwrap();
        assert!(
            end.left() >= area.left() && end.right() <= area.right() + px(1.),
            "{width}/{scale} {end:?} outside {area:?}"
        );
        scroll.set_offset(point(px(0.), px(0.)));
        draw(v);
        if f32::from(scroll.max_offset().x) > 1.0 {
            v.simulate_event(gpui_kit::ScrollEvent {
                position: area.center(),
                delta: gpui_kit::ScrollDelta::Lines(point(0.0, -3.0)),
                ..Default::default()
            });
            draw(v);
            let after_wheel = scroll.offset().x;
            assert!(after_wheel < px(0.), "{width}/{scale} mouse wheel did not scroll toolbar");
            v.simulate_event(gpui_kit::ScrollEvent {
                position: area.center(),
                delta: gpui_kit::ScrollDelta::Pixels(point(px(20.0), px(0.0))),
                ..Default::default()
            });
            draw(v);
            assert!(scroll.offset().x > after_wheel, "{width}/{scale} touchpad scroll did not move toolbar");
            scroll.set_offset(point(px(0.), px(0.)));
            scrolled_toolbar = true;
        }
    }
    assert!(scrolled_toolbar);
    v.simulate_resize(gpui_kit::size(px(1260.), px(780.)));
    app.update_in(v, |a, w, cx| a.set_ui_scale_percent(100, Some(w), cx));
    draw(v);
    let open_preferences = |v: &mut VisualTestContext| {
        let shortcut = if cfg!(target_os = "macos") { "cmd-," } else { "ctrl-," };
        v.simulate_keystrokes(shortcut);
        draw(v);
        assert_eq!(app.read_with(v, |a, _| a.modal.clone()), ActiveModal::Preferences(PrefsTab::Appearance));
    };
    open_preferences(v);
    assert!(app.read_with(v, |a, _| a.settings.show_welcome_dialog));
    click(v, "pr-welcome-dlg");
    click(v, "prefs-cancel-btn");
    assert!(app.read_with(v, |a, _| a.settings.show_welcome_dialog && a.modal == ActiveModal::None));
    assert!(AppSettings::load_from_path(&path).show_welcome_dialog);
    open_preferences(v);
    click(v, "pr-welcome-dlg");
    v.simulate_keystrokes("escape");
    draw(v);
    assert!(app.read_with(v, |a, _| a.settings.show_welcome_dialog && a.modal == ActiveModal::None));
    app.update(v, |a, _| a.settings_path = path.join("not-writable.json"));
    open_preferences(v);
    click(v, "prefs-ok-btn");
    assert!(app.read_with(v, |a, _| a.settings_failure.get() && matches!(a.modal, ActiveModal::Preferences(_))));
    app.update(v, |a, _| a.settings_path = path.clone());
    click(v, "prefs-ok-btn");
    assert!(app.read_with(v, |a, _| !a.settings_failure.get() && a.modal == ActiveModal::None));
    v.simulate_keystrokes("f7");
    draw(v);
    assert_eq!(app.read_with(v, |a, _| a.modal.clone()), ActiveModal::None);
}
#[gpui_kit::test]
fn ux_context_shortcut_pull_and_drafts(cx: &mut TestAppContext) {
    let (_a, ra) = create_temp_git_repo();
    let (_b, rb) = create_temp_git_repo();
    rb.create_branch("other", None, true).unwrap();
    let d = TempDir::new().unwrap();
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::actions::bind_shortcuts(cx);
    });
    let (app, v) = cx.add_window_view(|w, cx| {
        let mut s = AppSettings::default();
        s.updates.auto_check_on_startup = false;
        PathFinderApp::new(s, d.path().join("preferences.json"), Some(ra.root().to_path_buf()), w, cx)
    });
    v.simulate_resize(gpui_kit::size(px(1400.), px(900.)));
    draw(v);
    app.update(v, |a, cx| {
        a.open_context_menu(
            ContextMenuTarget::LocalBranch { name: "main".into(), is_current: true },
            point(px(100.), px(120.)),
            cx,
        )
    });
    draw(v);
    v.simulate_keystrokes("alt-shift-pageup");
    draw(v);
    assert!(app.read_with(v, |a, _| matches!(a.modal, ActiveModal::PushTo { .. }) && a.context_menu.is_none()));

    v.simulate_keystrokes("escape");
    draw(v);
    app.update_in(v, |a, w, cx| a.commit_message_input.update(cx, |s, cx| s.set_value("draft A", w, cx)));
    app.update(v, |a, cx| {
        a.open_context_menu(
            ContextMenuTarget::Repository {
                path: rb.root().to_path_buf(),
                name: "other".into(),
                is_open: false,
                favorite: false,
            },
            point(px(100.), px(120.)),
            cx,
        )
    });
    draw(v);
    click(v, "ctx-repo-pull");
    app.read_with(v, |a, cx| {
        assert!(matches!(a.modal, ActiveModal::PullOptions { .. }));
        assert_eq!(a.modal_input_2.read(cx).value().as_ref(), "other");
    });
    v.simulate_keystrokes("escape");
    draw(v);
    click(v, "tb-commit");
    app.read_with(v, |a, cx| {
        assert!(a.commit_message_input.read(cx).value().is_empty());
        assert_eq!(a.modal, ActiveModal::CommitDialog);
    });
    v.simulate_keystrokes("escape");
    draw(v);
    app.update(v, |a, cx| a.open_repository_path(ra.root().into(), cx).unwrap());
    draw(v);
    app.read_with(v, |a, cx| assert_eq!(a.commit_message_input.read(cx).value().as_ref(), "draft A"));
}
#[gpui_kit::test]
fn ux_commit_preserves_excluded_index(cx: &mut TestAppContext) {
    let (_a, r) = create_temp_git_repo();
    let file = r.root().join("src/main.rs");
    fs::write(&file, "only in index\n").unwrap();
    fs::write(r.root().join("src/other.rs"), "other\n").unwrap();
    r.stage_files(&["src/main.rs".into(), "src/other.rs".into()]).unwrap();
    fs::write(&file, "worktree version\n").unwrap();
    let d = TempDir::new().unwrap();
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::actions::bind_shortcuts(cx);
    });
    let (app, v) = cx.add_window_view(|w, cx| {
        let mut s = AppSettings::default();
        s.updates.auto_check_on_startup = false;
        PathFinderApp::new(s, d.path().join("preferences.json"), Some(r.root().to_path_buf()), w, cx)
    });
    v.simulate_resize(gpui_kit::size(px(1400.), px(900.)));
    draw(v);
    click(v, "tb-commit");
    let before = r.read_index_editor_contents("src/main.rs").unwrap();
    app.update_in(v, |a, w, cx| {
        assert!(a.active_tab_mut().unwrap().commit_checked_files.remove("src/main.rs"));
        a.commit_message_input.update(cx, |s, cx| s.set_value("select other", w, cx));
        cx.notify();
    });
    draw(v);
    app.update_in(v, |a, w, cx| {
        a.commit_message_input.update(cx, |s, cx| s.set_value("select other   \n# ignore", w, cx))
    });
    draw(v);
    click(v, "cd-ok");
    assert!(app.read_with(v, |a, _| matches!(a.modal, ActiveModal::CommitComments { dialog: true, .. })));
    click(v, "m-cancel");
    assert_eq!(app.read_with(v, |a, _| a.modal.clone()), ActiveModal::CommitDialog);
    click(v, "cd-ok");
    click(v, "strip-comments");
    assert_eq!(r.read_index_editor_contents("src/main.rs").unwrap(), before);
    assert_eq!(r.last_commit_message().unwrap().trim(), "select other");
}

#[test]
fn ux_multihunk_stage_unstage_and_discard() {
    use crate::git::{DiffLineKind, DiffOptions, PartialPatchAction};
    let (_dir, repo) = create_temp_git_repo();
    let path = "src/main.rs";
    let file = repo.root().join(path);
    let base = (0..60).map(|n| format!("row {n}\n")).collect::<String>();
    fs::write(&file, &base).unwrap();
    repo.stage_files(&[path.to_owned()]).unwrap();
    repo.commit(&CommitOptions { message: "base".into(), ..Default::default() }).unwrap();
    let changed = base.replace("row 2\n", "new top\n").replace("row 56\n", "new bottom\n");
    fs::write(&file, &changed).unwrap();
    let fd = repo.diff(&DiffScope::WorkingTreeVsIndex, Some(path), &DiffOptions::default()).unwrap().remove(0);
    assert_eq!(fd.hunks.len(), 2);
    let mut lines = Vec::new();
    for (h, hunk) in fd.hunks.iter().enumerate().rev() {
        for (i, l) in hunk.lines.iter().enumerate() {
            if matches!(l.kind, DiffLineKind::Addition | DiffLineKind::Deletion) {
                lines.push((h, i));
            }
        }
    }
    repo.apply_selected_lines(&fd, &lines, PartialPatchAction::Stage).unwrap();
    assert_eq!(repo.read_index_editor_contents(path).unwrap().1.unwrap(), changed);
    repo.apply_selected_lines(&fd, &lines, PartialPatchAction::Unstage).unwrap();
    assert_eq!(repo.read_index_editor_contents(path).unwrap().1.unwrap(), base);
    repo.apply_selected_lines(&fd, &lines, PartialPatchAction::Discard).unwrap();
    assert_eq!(fs::read_to_string(file).unwrap().replace("\r\n", "\n"), base);
}

#[test]
fn ux_rename_preview_does_not_change_index() {
    let (_dir, repo) = create_temp_git_repo();
    let old = "src/main.rs";
    let new = "src/renamed.rs";
    fs::rename(repo.root().join(old), repo.root().join(new)).unwrap();
    let before = repo.read_index_editor_contents(old).unwrap();
    let detected = repo.clone().with_rename_detection(true, true).status(false).unwrap();
    assert_eq!(detected.entries.iter().find(|e| e.path == new).unwrap().orig_path.as_deref(), Some(old));
    assert_eq!(repo.read_index_editor_contents(old).unwrap(), before);
    assert!(repo.read_index_editor_contents(new).unwrap().1.is_none());
    assert!(
        repo.with_rename_detection(false, true)
            .status(false)
            .unwrap()
            .entries
            .iter()
            .all(|e| e.orig_path.is_none())
    );
}

#[gpui_kit::test]
fn ux_compare_cancel_reload_and_history(cx: &mut TestAppContext) {
    let (_dir, repo) = create_temp_git_repo();
    let path = "src/main.rs";
    fs::write(repo.root().join(path), "local change\n").unwrap();
    let d = TempDir::new().unwrap();
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::actions::bind_shortcuts(cx);
    });
    let (app, v) = cx.add_window_view(|w, cx| {
        let mut settings = AppSettings::default();
        settings.updates.auto_check_on_startup = false;
        PathFinderApp::new(settings, d.path().join("preferences.json"), Some(repo.root().to_path_buf()), w, cx)
    });
    v.simulate_resize(gpui_kit::size(px(1400.), px(900.)));
    draw(v);
    app.update(v, |a, cx| a.open_file_compare(Some(path.into()), cx));
    draw(v);
    app.update_in(v, |a, w, cx| {
        a.start_file_compare_edit_at_line(None, w, cx);
        a.code_editor_input.update(cx, |s, cx| s.set_value("unsaved", w, cx));
    });
    draw(v);
    click(v, "fc-close");
    assert!(app.read_with(v, |a, _| matches!(a.modal, ActiveModal::UnsavedCompare { reload: false, .. })));
    click(v, "m-cancel");
    app.read_with(v, |a, cx| assert_eq!(a.code_editor_input.read(cx).value().as_ref(), "unsaved"));
    click(v, "fc-reload");
    click(v, "discard-compare");
    assert_eq!(fs::read_to_string(repo.root().join(path)).unwrap(), "local change\n");
    app.update(v, |a, cx| a.open_commit_file_compare("HEAD".into(), path.into(), 0, cx));
    draw(v);
    click(v, "fc-reload");
    app.read_with(v,|a,_|assert!(matches!(&a.active_tab().unwrap().special_view,ActiveSpecialView::FileCompare{scope:DiffScope::Commit(h),right_content,..} if h=="HEAD" && !right_content.contains("local change"))));
}
