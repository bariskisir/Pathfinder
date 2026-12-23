use super::*;

pub(super) fn ie_tb_btn(
    id: &'static str,
    icon: IconName,
    label: String,
    icon_color: gpui_kit::Hsla,
    enabled: bool,
    active: bool,
    p: &PathFinderPalette,
) -> gpui_kit::Stateful<gpui_kit::Div> {
    let fg = color_to_hsla(p.tab_active_fg);
    let muted = color_to_hsla(p.muted_fg);
    let hover = color_to_hsla(p.list_hover_bg);
    let active_bg = color_to_hsla(p.widget_bg);

    let mut btn = div()
        .id(id)
        .debug_selector(move || id.to_string())
        .min_w(px(52.0))
        .h(px(42.0))
        .px(px(7.0))
        .rounded(px(f32::from(p.control_radius_px)))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(2.0))
        .bg(if active { active_bg } else { gpui_kit::transparent_black() })
        .child(Icon::new(icon).size(px(15.0)).text_color(if enabled { icon_color } else { muted.opacity(0.45) }))
        .child(
            div()
                .text_size(rems(0.625))
                .text_color(if enabled { fg } else { muted.opacity(0.5) })
                .whitespace_nowrap()
                .child(label),
        );
    if enabled {
        btn = btn.cursor_pointer().hover(move |s| s.bg(hover));
    }
    btn
}

pub(super) fn ie_take_btn(
    id: &'static str,
    arrow_icon: IconName,
    label: String,
    enabled: bool,
    p: &PathFinderPalette,
) -> gpui_kit::Stateful<gpui_kit::Div> {
    let fg = color_to_hsla(p.tab_active_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let hover = color_to_hsla(p.list_hover_bg);
    let widget = color_to_hsla(p.widget_bg);

    let mut btn = div()
        .id(id)
        .debug_selector(move || id.to_string())
        .min_w(px(54.0))
        .h(px(42.0))
        .px(px(7.0))
        .rounded(px(f32::from(p.control_radius_px)))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(2.0))
        .child(
            div()
                .w(px(16.0))
                .h(px(14.0))
                .rounded(px(2.0))
                .bg(if enabled { widget } else { gpui_kit::transparent_black() })
                .border_1()
                .border_color(if enabled { border } else { border.opacity(0.45) })
                .flex()
                .items_center()
                .justify_center()
                .child(Icon::new(arrow_icon).size(px(11.0)).text_color(if enabled {
                    fg
                } else {
                    muted.opacity(0.45)
                })),
        )
        .child(
            div()
                .text_size(rems(0.625))
                .text_color(if enabled { fg } else { muted.opacity(0.5) })
                .whitespace_nowrap()
                .child(label),
        );
    if enabled {
        btn = btn.cursor_pointer().hover(move |s| s.bg(hover));
    }
    btn
}
