use super::*;

pub(super) fn fc_tb_btn(
    id: &'static str,
    icon: IconName,
    label: String,
    icon_color: gpui_kit::Hsla,
    active: bool,
    p: &PathFinderPalette,
) -> gpui_kit::Stateful<gpui_kit::Div> {
    let fg = color_to_hsla(p.tab_active_fg);
    let hover = color_to_hsla(p.list_hover_bg);
    let active_bg = color_to_hsla(p.widget_bg);
    div()
        .id(id)
        .debug_selector(move || id.to_string())
        .min_w(px(46.0))
        .h(px(42.0))
        .px(px(7.0))
        .rounded(px(4.0))
        .cursor_pointer()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(2.0))
        .bg(if active { active_bg } else { gpui_kit::transparent_black() })
        .hover(move |s| s.bg(hover))
        .child(Icon::new(icon).size(px(15.0)).text_color(icon_color))
        .child(div().text_size(rems(0.625)).text_color(fg).whitespace_nowrap().child(label))
}
