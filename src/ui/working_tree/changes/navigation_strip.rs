use super::*;

pub(super) fn render(
    app: &mut PathFinderApp,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> AnyElement {
    let muted = color_to_hsla(p.muted_fg);
    let fg = color_to_hsla(p.editor_fg);
    let hover = color_to_hsla(p.list_hover_bg);
    let widget_bg = color_to_hsla(p.widget_bg);
    let find = app.changes_find_open;
    let id = if find { "changes-find-strip" } else { "changes-goto-strip" };
    let mut strip = div()
        .id(id)
        .debug_selector(move || id.to_string())
        .w_full()
        .px(px(8.0))
        .py(px(4.0))
        .bg(color_to_hsla(p.panel_bg))
        .border_b_1()
        .border_color(color_to_hsla(p.border))
        .flex()
        .items_center()
        .gap(px(6.0))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());

    if find {
        let position = app.changes_find_position(cx);
        let enabled = position.is_some_and(|(_, count)| count > 0);
        strip = strip.child(div().min_w(px(0.0)).w(px(220.0)).child(Input::new(&app.changes_find_input).small()));
        if let Some((current, count)) = position {
            let label = if count == 0 {
                cat.t("changes.find_no_matches").to_string()
            } else {
                format!("{current}/{count}")
            };
            strip = strip.child(
                div()
                    .debug_selector(|| "ch-find-count".to_string())
                    .text_xs()
                    .text_color(muted)
                    .whitespace_nowrap()
                    .child(label),
            );
        }
        for (id, icon, direction, tooltip) in [
            ("ch-find-prev", "▲", -1, "changes.menu_find_prev"),
            ("ch-find-next", "▼", 1, "changes.menu_find_next"),
        ] {
            let tip = cat.t(tooltip).to_string();
            strip = strip.child(
                div()
                    .id(id)
                    .debug_selector(move || id.to_string())
                    .flex_shrink_0()
                    .px(px(6.0))
                    .py(px(2.0))
                    .rounded(px(3.0))
                    .bg(widget_bg)
                    .text_xs()
                    .text_color(if enabled { fg } else { muted })
                    .tooltip(move |w, cx| Tooltip::new(tip.clone()).build(w, cx))
                    .when(enabled, |el| {
                        el.cursor_pointer()
                            .hover(move |s| s.bg(hover))
                            .on_click(cx.listener(move |this, _, _, cx| this.step_changes_find(direction, cx)))
                    })
                    .child(icon),
            );
        }
    } else {
        let enabled = app.changes_goto_target(cx).is_some();
        strip = strip
            .child(div().text_xs().text_color(muted).child(cat.t("changes.menu_goto_line").to_string()))
            .child(div().min_w(px(0.0)).w(px(120.0)).child(Input::new(&app.changes_goto_line_input).small()))
            .child(
                div()
                    .id("ch-goto-ok")
                    .debug_selector(|| "ch-goto-ok".to_string())
                    .flex_shrink_0()
                    .px(px(8.0))
                    .py(px(3.0))
                    .rounded(px(3.0))
                    .text_xs()
                    .bg(if enabled { color_to_hsla(p.accent_blue) } else { widget_bg })
                    .text_color(if enabled { color_to_hsla(p.accent_blue_fg) } else { muted })
                    .when(enabled, |el| {
                        el.cursor_pointer().on_click(
                            cx.listener(|this, _, window, cx| this.execute_changes_goto_line(window, cx)),
                        )
                    })
                    .child(cat.t("common.ok").to_string()),
            );
    }
    let close_id = if find { "ch-find-close" } else { "ch-goto-close" };
    let close_tip = cat.t("common.close").to_string();
    strip
        .child(
            div()
                .id(close_id)
                .debug_selector(move || close_id.to_string())
                .ml_auto()
                .flex_shrink_0()
                .px(px(6.0))
                .py(px(2.0))
                .rounded(px(3.0))
                .text_xs()
                .text_color(muted)
                .cursor_pointer()
                .tooltip(move |w, cx| Tooltip::new(close_tip.clone()).build(w, cx))
                .hover(move |s| s.bg(hover).text_color(fg))
                .on_click(cx.listener(|this, _, window, cx| this.close_changes_input(window, cx)))
                .child("×"),
        )
        .into_any_element()
}
