use crate::state::{ActiveModal, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::app_logo_image;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ObjectFit, ParentElement, StatefulInteractiveElement,
    Styled, StyledImage, Window, div, img, px,
};
use pathfinder_core::{APP_NAME, APP_VERSION};

/// Welcome screen rendered when no repository tab is currently open.
pub(super) fn render_welcome_screen(
    app: &mut PathFinderApp,
    _window: &mut Window,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let p = app.palette.clone();
    let welcome_title = app.tf(
        "app.welcome_title",
        &[("name", APP_NAME), ("version", APP_VERSION)],
    );
    let description = app.t("app.description").to_string();
    let open_lbl = app.t("welcome.open_repo").to_string();
    let clone_lbl = app.t("welcome.clone_repo").to_string();
    let init_lbl = app.t("welcome.init_repo").to_string();

    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);
    let border = color_to_hsla(p.border);
    let card_bg = color_to_hsla(p.sidebar_bg);

    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .child(
            div()
                .w(px(520.0))
                .p(px(28.0))
                .rounded(px(8.0))
                .bg(card_bg)
                .border_1()
                .border_color(border)
                .flex()
                .flex_col()
                .items_center()
                .gap(px(14.0))
                .child(
                    img(app_logo_image())
                        .w(px(64.0))
                        .h(px(64.0))
                        .rounded(px(14.0))
                        .object_fit(ObjectFit::Contain),
                )
                .child(
                    div()
                        .text_xl()
                        .font_weight(gpui_kit::FontWeight::BOLD)
                        .text_color(fg)
                        .child(welcome_title),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(muted)
                        .text_center()
                        .child(description),
                )
                .child(
                    div()
                        .mt(px(6.0))
                        .flex()
                        .gap(px(10.0))
                        .child(
                            div()
                                .id("wlc-open")
                                .px(px(14.0))
                                .py(px(7.0))
                                .rounded(px(4.0))
                                .bg(accent)
                                .text_color(accent_fg)
                                .text_xs()
                                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                .cursor_pointer()
                                .on_click(
                                    cx.listener(|this, _, _, cx| this.open_repository_picker(cx)),
                                )
                                .child(open_lbl),
                        )
                        .child(
                            div()
                                .id("wlc-clone")
                                .px(px(14.0))
                                .py(px(7.0))
                                .rounded(px(4.0))
                                .bg(color_to_hsla(p.widget_bg))
                                .border_1()
                                .border_color(border)
                                .text_color(fg)
                                .text_xs()
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, w, cx| {
                                    this.open_clone_wizard(w, cx);
                                }))
                                .child(clone_lbl),
                        )
                        .child(
                            div()
                                .id("wlc-init")
                                .px(px(14.0))
                                .py(px(7.0))
                                .rounded(px(4.0))
                                .bg(color_to_hsla(p.widget_bg))
                                .border_1()
                                .border_color(border)
                                .text_color(fg)
                                .text_xs()
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, w, cx| {
                                    this.open_modal_with_defaults(
                                        ActiveModal::InitRepo,
                                        ("Folder", ""),
                                        ("Branch", "main"),
                                        ("", ""),
                                        w,
                                        cx,
                                    );
                                }))
                                .child(init_lbl),
                        ),
                ),
        )
}
