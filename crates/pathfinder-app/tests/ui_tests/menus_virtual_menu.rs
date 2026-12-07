use super::common::prelude::*;

pub fn verify_overflow_and_notifications(
    app_entity: &Entity<PathFinderApp>,
    cx: &mut VisualTestContext,
) {
    // 5. Verify tall `Local` menu overflows with ▲ / ▼ scroll buttons & bottom viewport margin
    //    when the window height is compact (520px), keeping all items reachable via scroll controls.
    let (win_handle, orig_size) =
        cx.update(|window, _| (window.window_handle(), window.viewport_size()));
    cx.simulate_window_resize(
        win_handle,
        gpui_kit::size(orig_size.width, gpui_kit::px(520.0)),
    );
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    let local_btn = cx.debug_bounds("menu-btn-Local").unwrap();
    cx.simulate_mouse_down(local_btn.center(), MouseButton::Left, Default::default());
    cx.simulate_mouse_up(local_btn.center(), MouseButton::Left, Default::default());
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });

    let vp_h = cx.update(|window, _| f32::from(window.viewport_size().height));
    let local_dd = cx
        .debug_bounds("menu-dd-Local")
        .expect("Local dropdown must exist");
    assert!(
        f32::from(local_dd.bottom()) <= vp_h - 40.0,
        "Tall Local menu must keep bottom margin inside viewport (bottom={}, vp_h={})",
        f32::from(local_dd.bottom()),
        vp_h
    );

    let down_btn = cx
        .debug_bounds("menu-scroll-down")
        .expect("Overflowing Local menu MUST render ▼ scroll-down button");
    assert_eq!(app_entity.read_with(cx, |app, _| app.menu_scroll_offset), 0);
    cx.simulate_mouse_move(down_btn.center(), None, Default::default());
    cx.simulate_click(down_btn.center(), Default::default());
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    assert!(
        app_entity.read_with(cx, |app, _| app.menu_scroll_offset) > 0,
        "Clicking ▼ must advance menu_scroll_offset"
    );

    let up_btn = cx
        .debug_bounds("menu-scroll-up")
        .expect("Overflowing Local menu MUST render ▲ scroll-up button");
    cx.simulate_mouse_move(up_btn.center(), None, Default::default());
    cx.simulate_click(up_btn.center(), Default::default());
    cx.run_until_parked();
    assert_eq!(
        app_entity.read_with(cx, |app, _| app.menu_scroll_offset),
        0,
        "Clicking ▲ must scroll menu back up"
    );
    cx.simulate_window_resize(win_handle, orig_size);
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });

    // 6. Verify clicking Window -> Output Console toggles output pane live!
    let win_btn = cx.debug_bounds("menu-btn-Window").unwrap();
    cx.simulate_mouse_down(win_btn.center(), MouseButton::Left, Default::default());
    cx.simulate_mouse_up(win_btn.center(), MouseButton::Left, Default::default());
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });

    assert!(!app_entity.read_with(cx, |app, _| app.settings.pane_visibility.output));
    let out_item = cx
        .debug_bounds("mi-pane-output")
        .expect("Window -> Output menu item bounds must exist");
    cx.simulate_mouse_move(out_item.center(), None, Default::default());
    cx.simulate_click(out_item.center(), Default::default());
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    assert!(app_entity.read_with(cx, |app, _| app.settings.pane_visibility.output));
    assert!(app_entity.read_with(cx, |app, _| app.open_menu.is_none()));

    // 7. Verify notification bar renders at the BOTTOM directly above the status bar!
    app_entity.update(cx, |app, cx| {
        app.notify_toast(ToastKind::Success, "Commit created successfully", cx);
    });
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    let notif_bounds = cx
        .debug_bounds("bottom-notification-bar")
        .expect("Bottom notification bar must be visible when toast is set");
    let status_bounds = cx
        .debug_bounds("status-bar")
        .expect("Status bar bounds must exist");
    assert!(
        (f32::from(notif_bounds.bottom()) - f32::from(status_bounds.origin.y)).abs() <= 2.0,
        "Notification bar must sit directly above status bar (notif.bottom={}, status.top={})",
        f32::from(notif_bounds.bottom()),
        f32::from(status_bounds.origin.y)
    );
}
