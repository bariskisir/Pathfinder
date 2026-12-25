mod agents_actions;
mod agents_view;
mod commit_shortcuts;
mod helpers;
mod review_board;
mod review_board_layout;
mod ssh_host;
mod worktree_shortcuts;

use crate::foundation::AppSettings;
use crate::state::ActiveModal;
use crate::state::PrefsTab;
use crate::state::ToastKind;
use gpui_kit::TestAppContext;
use gpui_kit::px;
use helpers::bare_branch_hash;
use helpers::click_selector;
use helpers::create_bare_and_amended_clone;
use helpers::draw;
use helpers::init_app;
use helpers::scroll_selector_y;
use pretty_assertions::assert_eq;

#[gpui_kit::test]
fn test_preferences_scrollbar_layout_does_not_overlap_any_tab(cx: &mut TestAppContext) {
    let (_dir, _sp, app, vcx) = init_app(cx, None, false);

    let tabs = [
        PrefsTab::Appearance,
        PrefsTab::Git,
        PrefsTab::Diff,
        PrefsTab::Workspace,
        PrefsTab::Updates,
        PrefsTab::Telemetry,
        PrefsTab::ExternalTools,
        PrefsTab::Shortcuts,
        PrefsTab::LowLevel,
    ];
    for tab in tabs {
        app.update_in(vcx, |a, w, cx| a.open_preferences_modal(tab, w, cx));
        draw(vcx);

        let tree_panel = vcx.debug_bounds("prefs-tree-panel").expect("prefs-tree-panel must exist");
        let tree_sb = vcx.debug_bounds("prefs-tree-scrollbar-lane").expect("prefs-tree-scrollbar-lane must exist");
        assert!(
            tree_panel.right() <= tree_sb.left(),
            "tab {tab:?}: tree scrollbar ({tree_sb:?}) must sit outside tree panel ({tree_panel:?})"
        );

        let content = vcx.debug_bounds("prefs-content-panel").expect("prefs-content-panel must exist");
        let scrollbar = vcx.debug_bounds("prefs-scrollbar-lane").expect("prefs-scrollbar-lane must exist");
        assert!(
            content.right() <= scrollbar.left(),
            "tab {tab:?}: scrollbar ({scrollbar:?}) must sit outside content ({content:?})"
        );
        assert!(scrollbar.size.width >= px(14.0));
    }

    scroll_selector_y(vcx, "prefs-content-panel", -120.0);
    app.read_with(vcx, |a, _| {
        assert!(a.prefs_scroll_handle.offset().y < px(0.0), "preferences scroll panel should scroll vertically");
    });
}

#[gpui_kit::test]
fn test_allow_force_push_preference_default_off_toggle_and_persistence(cx: &mut TestAppContext) {
    let (_dir, settings_path, app, vcx) = init_app(cx, None, false);

    app.read_with(vcx, |a, _| assert!(!a.settings.allow_force_push));
    app.update_in(vcx, |a, w, cx| a.open_preferences_modal(PrefsTab::Git, w, cx));
    scroll_selector_y(vcx, "prefs-content-panel", -300.0);
    click_selector(vcx, "pr-allow-force-push");

    app.read_with(vcx, |a, _| assert!(a.settings.allow_force_push));
    let persisted = AppSettings::load_from_path(&settings_path);
    assert!(persisted.allow_force_push);

    click_selector(vcx, "pr-allow-force-push");
    app.read_with(vcx, |a, _| assert!(!a.settings.allow_force_push));
    let persisted_off = AppSettings::load_from_path(&settings_path);
    assert!(!persisted_off.allow_force_push);
}

#[gpui_kit::test]
fn test_telemetry_preference_defaults_off_and_persists(cx: &mut TestAppContext) {
    let (_dir, settings_path, app, vcx) = init_app(cx, None, false);

    app.read_with(vcx, |a, _| assert!(!a.settings.telemetry_enabled));
    app.update_in(vcx, |a, w, cx| a.open_preferences_modal(PrefsTab::Telemetry, w, cx));
    draw(vcx);
    click_selector(vcx, "pr-telemetry-enabled");

    app.read_with(vcx, |a, _| assert!(a.settings.telemetry_enabled));
    let persisted = AppSettings::load_from_path(&settings_path);
    assert!(persisted.telemetry_enabled);
}

#[gpui_kit::test]
fn test_push_rejection_when_preference_disabled_points_to_preferences(cx: &mut TestAppContext) {
    let (_dir, _sp, app, vcx) = init_app(cx, None, false);

    let stderr = "To origin\n ! [rejected] main -> main (non-fast-forward)\nerror: failed to push";
    app.update(vcx, |a, cx| {
        assert!(a.handle_push_rejection_stderr(None, None, false, false, stderr, cx));
    });
    draw(vcx);

    app.read_with(vcx, |a, _| {
        assert!(matches!(a.modal, ActiveModal::ForcePushConfirm { .. }));
    });
    assert!(
        vcx.debug_bounds("fp-confirm").is_none(),
        "Force Push action button must not appear when allow_force_push is OFF"
    );
    assert!(vcx.debug_bounds("fp-open-prefs").is_some());
    assert!(vcx.debug_bounds("fp-close").is_some());

    click_selector(vcx, "fp-open-prefs");
    app.read_with(vcx, |a, _| {
        assert_eq!(a.modal, ActiveModal::Preferences(PrefsTab::Git));
    });
}

#[gpui_kit::test]
fn test_push_rejection_confirm_yes_forces_with_lease_and_no_aborts(cx: &mut TestAppContext) {
    let (_repo_dir, bare, work, orig_hash, amended_hash) = create_bare_and_amended_clone();
    let (_sdir, _sp, app, vcx) = init_app(cx, Some(work), true);

    app.update(vcx, crate::state::PathFinderApp::push_default);
    draw(vcx);
    app.read_with(vcx, |a, _| {
        assert!(matches!(a.modal, ActiveModal::ForcePushConfirm { .. }));
    });
    assert!(vcx.debug_bounds("fp-confirm").is_some());
    click_selector(vcx, "fp-cancel");
    app.read_with(vcx, |a, _| assert_eq!(a.modal, ActiveModal::None));
    assert_eq!(bare_branch_hash(&bare, "main"), orig_hash);

    app.update(vcx, crate::state::PathFinderApp::push_default);
    draw(vcx);
    click_selector(vcx, "fp-confirm");
    draw(vcx);
    app.read_with(vcx, |a, _| assert_eq!(a.modal, ActiveModal::None));
    assert_eq!(bare_branch_hash(&bare, "main"), amended_hash);
}

#[gpui_kit::test]
fn test_long_and_multiline_bottom_error_opens_scrollable_popup_with_copy_ok(cx: &mut TestAppContext) {
    let (_dir, _sp, app, vcx) = init_app(cx, None, false);

    app.update(vcx, |a, cx| a.notify_toast(ToastKind::Info, "Short ok", cx));
    draw(vcx);
    app.read_with(vcx, |a, _| assert_eq!(a.modal, ActiveModal::None));
    assert!(vcx.debug_bounds("bottom-notification-bar").is_some());

    let multiline = (1..=30).map(|i| format!("fatal: detailed git error line {i}")).collect::<Vec<_>>().join("\n");
    app.update(vcx, |a, cx| {
        a.notify_toast(ToastKind::Error, multiline.clone(), cx);
    });
    draw(vcx);

    let scroll = vcx.debug_bounds("msg-dialog-scroll").unwrap();
    let sb = vcx.debug_bounds("msg-dialog-scrollbar").unwrap();
    assert!(scroll.right() <= sb.left());
    assert!(vcx.debug_bounds("msg-dialog-copy").is_some());
    assert!(vcx.debug_bounds("msg-dialog-ok").is_some());

    click_selector(vcx, "msg-dialog-copy");
    let copied = vcx.read_from_clipboard().and_then(|c| c.text());
    assert_eq!(copied.as_deref(), Some(multiline.as_str()));

    click_selector(vcx, "msg-dialog-ok");
    app.read_with(vcx, |a, _| assert_eq!(a.modal, ActiveModal::None));

    assert!(vcx.debug_bounds("bottom-notification-details").is_some());
    click_selector(vcx, "bottom-notification-text");
    app.read_with(vcx, |a, _| {
        assert_eq!(a.modal, ActiveModal::MessageDialog { kind: ToastKind::Error, message: multiline.clone() });
    });
    click_selector(vcx, "msg-dialog-ok");

    let wide_line = format!("fatal: {}", "x".repeat(320));
    app.update(vcx, |a, cx| {
        a.notify_toast(ToastKind::Error, wide_line.clone(), cx);
    });
    draw(vcx);
    app.read_with(vcx, |a, _| {
        assert_eq!(a.modal, ActiveModal::MessageDialog { kind: ToastKind::Error, message: wide_line });
    });
}

#[gpui_kit::test]
fn test_bottom_notification_overlays_workspace_without_layout_shift(cx: &mut TestAppContext) {
    let (_repo_dir, _bare, work, _, _) = create_bare_and_amended_clone();
    let (_sdir, _sp, app, vcx) = init_app(cx, Some(work), false);

    assert!(vcx.debug_bounds("bottom-notification-bar").is_none());
    let host_before = vcx.debug_bounds("workspace-host").unwrap();
    let repos_before = vcx.debug_bounds("pane-repositories").unwrap();
    let status_before = vcx.debug_bounds("status-bar").unwrap();

    app.update(vcx, |a, cx| a.begin_job("Opening repository...", cx));
    draw(vcx);

    let notif_busy = vcx.debug_bounds("bottom-notification-bar").unwrap();
    let status_busy = vcx.debug_bounds("status-bar").unwrap();
    assert!((f32::from(notif_busy.bottom()) - f32::from(status_busy.origin.y)).abs() <= 2.0);
    assert_eq!(vcx.debug_bounds("workspace-host").unwrap(), host_before);
    assert_eq!(vcx.debug_bounds("pane-repositories").unwrap(), repos_before);
    assert_eq!(status_busy, status_before);

    click_selector(vcx, "toast-dismiss");
    assert!(vcx.debug_bounds("bottom-notification-bar").is_none());
    assert_eq!(vcx.debug_bounds("workspace-host").unwrap(), host_before);
    assert_eq!(vcx.debug_bounds("pane-repositories").unwrap(), repos_before);
    assert_eq!(vcx.debug_bounds("status-bar").unwrap(), status_before);

    app.update(vcx, |a, cx| a.notify_toast(ToastKind::Info, "Refreshed repository", cx));
    draw(vcx);

    let notif_toast = vcx.debug_bounds("bottom-notification-bar").unwrap();
    let status_toast = vcx.debug_bounds("status-bar").unwrap();
    assert!((f32::from(notif_toast.bottom()) - f32::from(status_toast.origin.y)).abs() <= 2.0);
    assert_eq!(vcx.debug_bounds("workspace-host").unwrap(), host_before);
    assert_eq!(vcx.debug_bounds("pane-repositories").unwrap(), repos_before);
    assert_eq!(status_toast, status_before);

    click_selector(vcx, "toast-dismiss");
    assert!(vcx.debug_bounds("bottom-notification-bar").is_none());
    assert_eq!(vcx.debug_bounds("workspace-host").unwrap(), host_before);
    assert_eq!(vcx.debug_bounds("pane-repositories").unwrap(), repos_before);
    assert_eq!(vcx.debug_bounds("status-bar").unwrap(), status_before);
}
