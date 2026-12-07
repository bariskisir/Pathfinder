use super::common::prelude::*;
use pathfinder_core::Perspective;

fn draw(vcx: &mut VisualTestContext) {
    vcx.run_until_parked();
    vcx.update(|w, cx| {
        w.draw(cx).clear(cx);
    });
    vcx.run_until_parked();
}

#[gpui_kit::test]
fn test_multi_commit_ctrl_shift_selection_and_squash_in_journal_and_log(cx: &mut TestAppContext) {
    let (repo_dir, repo) = create_temp_git_repo();
    let mut hashes = Vec::new();
    for (file, msg) in [
        ("c1.txt", "feat: one"),
        ("c2.txt", "feat: two"),
        ("c3.txt", "feat: three"),
        ("c4.txt", "feat: four"),
    ] {
        fs::write(repo.root().join(file), format!("{msg}\n")).unwrap();
        repo.stage_files(&[file.into()]).unwrap();
        let h = repo
            .commit(&CommitOptions {
                message: msg.into(),
                ..Default::default()
            })
            .unwrap();
        hashes.push(h);
    }
    let (h1, h2, h3, h4) = (
        hashes[0].clone(),
        hashes[1].clone(),
        hashes[2].clone(),
        hashes[3].clone(),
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

    // 1. Journal: Ctrl-toggle selects multiple commits; Shift-range selects contiguous range.
    app.update(vcx, |a, cx| {
        a.select_commit_single(h4.clone(), cx);
        a.select_commit_toggle(h2.clone(), cx);
    });
    draw(vcx);
    app.read_with(vcx, |a, _| {
        let tab = a.active_tab().unwrap();
        assert_eq!(tab.selected_commit_hashes.len(), 2);
        assert!(tab.is_commit_selected(&h4));
        assert!(tab.is_commit_selected(&h2));
        assert!(!tab.is_commit_selected(&h3));
    });

    // Shift-range in Journal from h4 down to h2 selects [h4, h3, h2].
    app.update(vcx, |a, cx| {
        a.select_commit_single(h4.clone(), cx);
        a.select_commit_range(h2.clone(), true, false, cx);
    });
    draw(vcx);
    app.read_with(vcx, |a, _| {
        let tab = a.active_tab().unwrap();
        assert_eq!(tab.selected_commit_hashes.len(), 3);
        assert!(tab.is_commit_selected(&h4));
        assert!(tab.is_commit_selected(&h3));
        assert!(tab.is_commit_selected(&h2));
        assert!(!tab.is_commit_selected(&h1));
    });

    // Right-clicking an already selected commit preserves the 3-commit selection!
    app.update_in(vcx, |a, window, cx| {
        a.handle_commit_row_right_click(
            h3.clone(),
            h3[..7].to_string(),
            "feat: three".into(),
            FocusedPane::Journal,
            point(px(200.0), px(200.0)),
            window,
            cx,
        );
    });
    draw(vcx);
    app.read_with(vcx, |a, _| {
        assert_eq!(a.active_tab().unwrap().selected_commit_hashes.len(), 3);
        assert!(a.context_menu.is_some());
    });

    // 2. Switch to Log Graph: verify Shift+Down keyboard extension works in Log Graph too!
    app.update(vcx, |a, cx| {
        a.close_context_menu(cx);
        a.set_perspective(Perspective::LogGraph, cx);
    });
    draw(vcx);
    draw(vcx);
    app.update_in(vcx, |a, window, cx| {
        a.focus_pane(FocusedPane::LogGraph, window, cx);
        a.select_commit_single(h3.clone(), cx);
        a.extend_file_selection(1, cx);
    });
    draw(vcx);
    app.read_with(vcx, |a, _| {
        let tab = a.active_tab().unwrap();
        assert_eq!(tab.selected_commit_hashes.len(), 2);
        assert!(tab.is_commit_selected(&h3));
        assert!(tab.is_commit_selected(&h2));
    });

    // 3. Open multi-commit squash modal for [h3, h2] -> chronological combined message pre-filled.
    let selected = app.read_with(vcx, |a, _| {
        a.active_tab().unwrap().selected_commit_hashes.clone()
    });
    app.update_in(vcx, |a, window, cx| {
        a.open_squash_selected_commits_modal(selected.clone(), window, cx);
    });
    draw(vcx);
    draw(vcx);
    app.read_with(vcx, |a, cx| {
        assert!(matches!(
            a.modal,
            ActiveModal::SquashCommits {
                ref selected_hashes,
                ..
            } if selected_hashes.len() == 2
        ));
        assert_eq!(
            a.code_editor_input.read(cx).value().as_str(),
            "feat: two\n\nfeat: three"
        );
    });

    // 4. Execute squash -> [h2, h3] squashed cleanly while h4 remains on top, zero error toasts!
    app.update(vcx, |a, cx| {
        a.toast = None;
        a.squash_selected_commits_async(selected, "feat: combined two and three".into(), cx);
    });
    draw(vcx);
    draw(vcx);
    app.read_with(vcx, |a, _| {
        assert!(
            !a.toast.as_ref().is_some_and(|t| t.kind == ToastKind::Error),
            "unexpected error toast: {:?}",
            a.toast
        );
    });
    let log = repo.log(&LogQuery::default()).unwrap();
    assert_eq!(log[0].subject, "feat: four");
    assert_eq!(log[1].subject, "feat: combined two and three");
    assert_eq!(log[2].subject, "feat: one");
}
