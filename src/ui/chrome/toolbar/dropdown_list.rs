use super::*;

pub(crate) fn render_toolbar_dropdown(
    app: &PathFinderApp,
    kind: ToolbarDropdown,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let bg = color_to_hsla(p.menu_bg);
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let sel_bg = color_to_hsla(p.accent_blue);
    let sel_fg = color_to_hsla(p.accent_blue_fg);

    let entries = build_entries(app, kind);
    let min_w = match kind {
        ToolbarDropdown::ApplyStash => 280.0,
        ToolbarDropdown::Pull | ToolbarDropdown::Push => 240.0,
        ToolbarDropdown::GitFlow => 210.0,
        _ => 185.0,
    };

    let mut list = div()
        .id(SharedString::from(format!("tb-dd-{kind:?}")))
        .debug_selector(move || format!("tb-dd-{kind:?}"))
        .min_w(px(min_w))
        .max_w(px(420.0))
        .p(px(4.0))
        .rounded(px(5.0))
        .bg(bg)
        .border_1()
        .border_color(border)
        .shadow_lg()
        .flex()
        .flex_col()
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| {
            cx.stop_propagation();
        })
        .on_mouse_down_out(cx.listener(|this, _evt: &MouseDownEvent, _, cx| {
            this.set_open_toolbar_dropdown(None, cx);
        }));

    for entry in entries {
        match entry {
            ToolbarDropdownEntry::Separator => {
                list = list.child(div().h(px(1.0)).w_full().my(px(3.0)).bg(border));
            }
            ToolbarDropdownEntry::Item { id, label, shortcut, enabled, marker, action } => {
                let id_dbg = id.clone();
                let mut row = div()
                    .id(SharedString::from(id))
                    .debug_selector(move || id_dbg)
                    .h(px(24.0))
                    .px(px(6.0))
                    .rounded(px(3.0))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(14.0))
                    .text_xs()
                    .text_color(if enabled { fg } else { muted })
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(4.0))
                            .min_w(px(0.0))
                            .child(
                                div()
                                    .w(px(14.0))
                                    .flex_shrink_0()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(marker.unwrap_or("")),
                            )
                            .child(div().whitespace_nowrap().overflow_hidden().child(label)),
                    );
                if !shortcut.is_empty() {
                    row = row.child(div().flex_shrink_0().text_color(muted).whitespace_nowrap().child(shortcut));
                }
                if enabled {
                    row = row.cursor_pointer().hover(move |s| s.bg(sel_bg).text_color(sel_fg)).on_click(
                        cx.listener(move |this, _, window, cx| {
                            this.open_toolbar_dropdown = None;
                            action(this, window, cx);
                        }),
                    );
                }
                list = list.child(row);
            }
        }
    }

    deferred(
        anchored()
            .anchor(Anchor::TopLeft)
            .snap_to_window_with_margin(px(8.0))
            .child(div().mt(px(2.0)).child(list)),
    )
    .with_priority(15)
}
