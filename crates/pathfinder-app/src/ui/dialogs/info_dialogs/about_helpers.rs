use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::app_logo_image;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ObjectFit, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, StyledImage, div, img, px, rems,
};
use pathfinder_core::{APP_NAME, APP_VERSION, Catalog, PathFinderPalette};

pub(super) fn render_header(p: &PathFinderPalette, cat: &Catalog) -> impl IntoElement + use<> {
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);
    let card_bg = color_to_hsla(p.sidebar_bg);

    div()
        .p(px(14.0))
        .rounded(px(8.0))
        .bg(card_bg)
        .border_1()
        .border_color(border)
        .flex()
        .items_center()
        .gap(px(14.0))
        .child(
            img(app_logo_image())
                .w(px(58.0))
                .h(px(58.0))
                .rounded(px(12.0))
                .object_fit(ObjectFit::Contain)
                .flex_shrink_0(),
        )
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            div()
                                .text_lg()
                                .font_weight(gpui_kit::FontWeight::BOLD)
                                .text_color(fg)
                                .child(APP_NAME),
                        )
                        .child(
                            div()
                                .px(px(7.0))
                                .py(px(1.5))
                                .rounded(px(10.0))
                                .bg(accent)
                                .text_color(accent_fg)
                                .text_size(rems(0.65625))
                                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                .child(format!("v{APP_VERSION}")),
                        ),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(muted)
                        .child(cat.t("app.description").to_string()),
                ),
        )
}

pub(super) fn link_card(
    id: &'static str,
    title: String,
    subtitle: String,
    url: &'static str,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let card_bg = color_to_hsla(p.sidebar_bg);
    let hover_bg = color_to_hsla(p.list_hover_bg);

    div()
        .id(SharedString::from(id))
        .debug_selector(move || id.to_string())
        .px(px(12.0))
        .py(px(8.0))
        .rounded(px(6.0))
        .bg(card_bg)
        .border_1()
        .border_color(border)
        .flex()
        .items_center()
        .justify_between()
        .gap(px(10.0))
        .cursor_pointer()
        .hover(move |s| s.bg(hover_bg).border_color(accent))
        .on_click(cx.listener(move |this, _, _, cx| {
            this.open_external_url(url, cx);
        }))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .overflow_hidden()
                .child(
                    div()
                        .text_xs()
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .text_color(fg)
                        .child(title),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(accent)
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .child(subtitle),
                ),
        )
        .child(div().text_sm().text_color(muted).child("↗"))
}

pub(super) fn sys_cell(
    label: String,
    value: String,
    p: &PathFinderPalette,
) -> impl IntoElement + use<> {
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let card_bg = color_to_hsla(p.sidebar_bg);

    div()
        .flex_1()
        .px(px(10.0))
        .py(px(7.0))
        .rounded(px(5.0))
        .bg(card_bg)
        .border_1()
        .border_color(border)
        .flex()
        .flex_col()
        .gap(px(2.0))
        .overflow_hidden()
        .child(
            div()
                .text_size(rems(0.65625))
                .text_color(muted)
                .child(label),
        )
        .child(
            div()
                .text_xs()
                .font_family("Consolas")
                .text_color(fg)
                .overflow_hidden()
                .whitespace_nowrap()
                .child(value),
        )
}
