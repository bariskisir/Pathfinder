use super::common::{
    click_selector, create_temp_git_repo, draw_frame, launch_app, right_click_selector,
};
use gpui_kit::TestAppContext;
use pathfinder_app::state::{ActiveModal, ActiveSpecialView, ContextMenuTarget};
use pathfinder_core::Perspective;
use pathfinder_git::CommitOptions;
use std::fs;

#[gpui_kit::test]
fn test_blame_right_click_context_menu_actions(cx: &mut TestAppContext) {
    let (repo_dir, repo) = create_temp_git_repo();

    fs::write(repo.root().join("src/note.rs"), "const V: u32 = 1;\n").unwrap();
    repo.stage_files(&["src/note.rs".to_string()]).unwrap();
    let c1 = repo
        .commit(&CommitOptions {
            message: "add note v1".into(),
            ..Default::default()
        })
        .unwrap();

    fs::write(
        repo.root().join("src/note.rs"),
        "const V: u32 = 2;\nconst EXTRA: u32 = 3;\n",
    )
    .unwrap();
    repo.stage_files(&["src/note.rs".to_string()]).unwrap();
    let c2 = repo
        .commit(&CommitOptions {
            message: "bump note to v2".into(),
            ..Default::default()
        })
        .unwrap();

    let (_sdir, app_entity, vcx) = launch_app(cx, repo_dir.path().to_path_buf());

    app_entity.update(vcx, |app, cx| {
        app.open_blame(Some("src/note.rs".into()), None, cx);
    });
    draw_frame(vcx);

    // 1. Right-click line 0 -> opens BlameLine context menu with all expected entries.
    right_click_selector(vcx, "bl-line-0");
    app_entity.read_with(vcx, |app, _| {
        let menu = app
            .context_menu
            .as_ref()
            .expect("right-click on blame line must open context menu");
        match &menu.target {
            ContextMenuTarget::BlameLine {
                path,
                commit_hash,
                summary,
                previous_commit,
                ..
            } => {
                assert_eq!(path, "src/note.rs");
                assert_eq!(commit_hash, &c2);
                assert_eq!(summary, "bump note to v2");
                assert!(previous_commit.is_some());
            }
            other => panic!("expected ContextMenuTarget::BlameLine, got {other:?}"),
        }
    });
    assert!(vcx.debug_bounds("ctx-blm-insp").is_some());
    assert!(vcx.debug_bounds("ctx-blm-log").is_some());
    assert!(vcx.debug_bounds("ctx-blm-parent").is_some());
    assert!(vcx.debug_bounds("ctx-blm-csha").is_some());
    assert!(vcx.debug_bounds("ctx-blm-cmsg").is_some());

    // 2. Show Commit opens CommitInspector modal for that commit.
    click_selector(vcx, "ctx-blm-insp");
    app_entity.read_with(vcx, |app, _| match &app.modal {
        ActiveModal::CommitInspector { hash, .. } => assert_eq!(hash, &c2),
        other => panic!("expected CommitInspector modal, got {other:?}"),
    });
    app_entity.update(vcx, |app, cx| {
        app.modal = ActiveModal::None;
        cx.notify();
    });
    draw_frame(vcx);

    // 3. Copy Commit ID copies full SHA to clipboard.
    right_click_selector(vcx, "bl-line-0");
    click_selector(vcx, "ctx-blm-csha");
    let copied_id = vcx.read_from_clipboard().and_then(|i| i.text());
    assert_eq!(copied_id.as_deref(), Some(c2.as_str()));

    // 4. Copy Commit Message copies commit summary to clipboard.
    right_click_selector(vcx, "bl-line-0");
    click_selector(vcx, "ctx-blm-cmsg");
    let copied_msg = vcx.read_from_clipboard().and_then(|i| i.text());
    assert_eq!(copied_msg.as_deref(), Some("bump note to v2"));

    // 5. Blame Parent navigates Blame view to the prior commit revision.
    right_click_selector(vcx, "bl-line-0");
    click_selector(vcx, "ctx-blm-parent");
    app_entity.read_with(vcx, |app, _| {
        match &app.active_tab().unwrap().special_view {
            ActiveSpecialView::Blame {
                revision, lines, ..
            } => {
                assert_eq!(revision.as_deref(), Some(c1.as_str()));
                assert_eq!(lines.len(), 1);
                assert!(lines[0].content.contains("V: u32 = 1"));
            }
            other => panic!("expected Blame at parent commit, got {other:?}"),
        }
    });

    // 6. Log for This Commit closes Blame and opens Log Graph focused on that commit.
    right_click_selector(vcx, "bl-line-0");
    click_selector(vcx, "ctx-blm-log");
    app_entity.read_with(vcx, |app, _| {
        assert_eq!(app.perspective, Perspective::LogGraph);
        assert!(matches!(
            app.active_tab().unwrap().special_view,
            ActiveSpecialView::None
        ));
        assert_eq!(
            app.active_tab().unwrap().selected_commit_hash.as_deref(),
            Some(c1.as_str())
        );
    });
}
