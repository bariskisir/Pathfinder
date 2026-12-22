use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::{PathFinderPalette, ThemePreference, UiFontFamily};

pub(super) fn render_font_family_selector(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let fg = color_to_hsla(p.editor_fg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);
    let sidebar_bg = color_to_hsla(p.sidebar_bg);
    let radius = px(f32::from(p.control_radius_px));

    let mut row = div()
        .w_full()
        .min_w(px(0.0))
        .flex()
        .flex_wrap()
        .gap(px(6.0));
    for family in UiFontFamily::ALL {
        let is_sel = app.settings.ui_font_family == family;
        row = row.child(
            div()
                .id(SharedString::from(format!("pref-font-{family:?}")))
                .debug_selector(move || format!("pref-font-{family:?}"))
                .px(px(10.0))
                .py(px(4.0))
                .rounded(radius)
                .cursor_pointer()
                .text_xs()
                .bg(if is_sel { accent } else { sidebar_bg })
                .border_1()
                .border_color(if is_sel { accent } else { border })
                .text_color(if is_sel { accent_fg } else { fg })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.set_ui_font_family(family, cx);
                }))
                .child(family.label()),
        );
    }
    row
}

pub(super) fn render_theme_cards(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let sidebar_bg = color_to_hsla(p.sidebar_bg);

    let radius = px(f32::from(p.control_radius_px));
    let mut cards = div().w_full().min_w(px(0.0)).flex().gap(px(8.0));
    for pref in ThemePreference::ALL {
        let selected = app.settings.theme == pref;
        let (sw1, sw2, sw3) = match pref {
            ThemePreference::Dark => (
                color_to_hsla(PathFinderPalette::dark().sidebar_bg),
                color_to_hsla(PathFinderPalette::dark().editor_bg),
                color_to_hsla(PathFinderPalette::dark().accent_blue),
            ),
            ThemePreference::Light => (
                color_to_hsla(PathFinderPalette::light().sidebar_bg),
                color_to_hsla(PathFinderPalette::light().editor_bg),
                color_to_hsla(PathFinderPalette::light().accent_blue),
            ),
            ThemePreference::System => (
                color_to_hsla(PathFinderPalette::dark().editor_bg),
                color_to_hsla(PathFinderPalette::light().editor_bg),
                color_to_hsla(PathFinderPalette::dark().accent_blue),
            ),
        };
        let pref_lbl = match pref {
            ThemePreference::System => t("theme.system"),
            ThemePreference::Dark => t("theme.dark"),
            ThemePreference::Light => t("theme.light"),
        };

        cards = cards.child(
            div()
                .id(SharedString::from(format!("pref-theme-{pref:?}")))
                .flex_1()
                .min_w(px(0.0))
                .overflow_hidden()
                .p(px(8.0))
                .rounded(radius)
                .cursor_pointer()
                .bg(sidebar_bg)
                .border_2()
                .border_color(if selected { accent } else { border })
                .flex()
                .flex_col()
                .gap(px(5.0))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.set_theme_preference(pref, Some(window), cx);
                }))
                .child(
                    div()
                        .flex()
                        .gap(px(4.0))
                        .child(
                            div()
                                .size(px(16.0))
                                .rounded(px(2.0))
                                .bg(sw1)
                                .border_1()
                                .border_color(border),
                        )
                        .child(
                            div()
                                .size(px(16.0))
                                .rounded(px(2.0))
                                .bg(sw2)
                                .border_1()
                                .border_color(border),
                        )
                        .child(div().size(px(16.0)).rounded(px(2.0)).bg(sw3)),
                )
                .child(
                    div()
                        .w_full()
                        .min_w(px(0.0))
                        .text_xs()
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .text_color(fg)
                        .whitespace_normal()
                        .child(pref_lbl),
                ),
        );
    }
    cards
}

pub(super) fn render_language_grid(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let fg = color_to_hsla(p.editor_fg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);
    let sidebar_bg = color_to_hsla(p.sidebar_bg);
    let radius = px(f32::from(p.control_radius_px));

    let active_lang = app.catalog.active_code().to_string();
    let mut lang_grid = div()
        .w_full()
        .min_w(px(0.0))
        .flex()
        .flex_wrap()
        .gap(px(6.0));
    for loc in app.catalog.available_locales().to_vec() {
        let is_sel = loc.code == active_lang;
        let code_click = loc.code.clone();
        lang_grid = lang_grid.child(
            div()
                .id(SharedString::from(format!("pref-lang-{}", loc.code)))
                .px(px(10.0))
                .py(px(5.0))
                .rounded(radius)
                .cursor_pointer()
                .text_xs()
                .bg(if is_sel { accent } else { sidebar_bg })
                .border_1()
                .border_color(if is_sel { accent } else { border })
                .text_color(if is_sel { accent_fg } else { fg })
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.set_language_in_window(&code_click, Some(window), cx);
                }))
                .child(format!("{} ({})", loc.native_name, loc.code)),
        );
    }
    lang_grid
}
