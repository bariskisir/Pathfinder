use super::appearance_scale::render_ui_scale_control;
use super::appearance_theme::{
    render_default_perspective, render_language_grid, render_theme_cards,
};
use super::controls::{pref_chk_row, pref_pill};
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use gpui_kit::{Context, InteractiveElement, IntoElement, ParentElement, Styled, div, px};
use pathfinder_core::PathFinderPalette;

pub(super) fn render(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);

    let ui_fs = app.settings.ui_font_size;
    let mono_fs = app.settings.mono_font_size;
    let sb_always = app.settings.scrollbar_always_visible;

    let locales_path_label = app
        .catalog
        .locale_directory()
        .map(|d| format!("{}: {}", t("prefs.locales_folder"), d.display()))
        .unwrap_or_else(|| {
            format!(
                "{}: {}",
                t("prefs.locales_folder"),
                t("prefs.locales_builtin")
            )
        });

    div()
        .id("prefs-appearance-body")
        .w_full()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .text_xs()
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .text_color(fg)
                .child(t("prefs.theme_heading")),
        )
        .child(render_theme_cards(app, p, cx))
        .child(render_ui_scale_control(app, p, cx))
        .child(div().h(px(1.0)).w_full().bg(border))
        .child(
            div()
                .text_xs()
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .text_color(fg)
                .child(t("prefs.language_heading")),
        )
        .child(render_language_grid(app, p, cx))
        .child(div().text_xs().text_color(muted).child(locales_path_label))
        .child(div().h(px(1.0)).w_full().bg(border))
        .child(
            div()
                .text_xs()
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .text_color(fg)
                .child(t("prefs.typography_heading")),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(16.0))
                .text_xs()
                .text_color(fg)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .child(div().text_color(muted).child(t("prefs.ui_font_size")))
                        .child(pref_pill(
                            "pr-uifs-dec",
                            "−",
                            false,
                            p,
                            cx,
                            Box::new(|a, _, cx| {
                                a.settings.ui_font_size =
                                    (a.settings.ui_font_size - 0.5).clamp(11.0, 16.0);
                                a.apply_appearance_prefs(cx);
                            }),
                        ))
                        .child(format!("{ui_fs:.1}px"))
                        .child(pref_pill(
                            "pr-uifs-inc",
                            "+",
                            false,
                            p,
                            cx,
                            Box::new(|a, _, cx| {
                                a.settings.ui_font_size =
                                    (a.settings.ui_font_size + 0.5).clamp(11.0, 16.0);
                                a.apply_appearance_prefs(cx);
                            }),
                        )),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .child(div().text_color(muted).child(t("prefs.mono_font_size")))
                        .child(pref_pill(
                            "pr-mfs-dec",
                            "−",
                            false,
                            p,
                            cx,
                            Box::new(|a, _, cx| {
                                a.settings.mono_font_size =
                                    (a.settings.mono_font_size - 0.5).clamp(10.5, 16.0);
                                a.apply_appearance_prefs(cx);
                            }),
                        ))
                        .child(format!("{mono_fs:.1}px"))
                        .child(pref_pill(
                            "pr-mfs-inc",
                            "+",
                            false,
                            p,
                            cx,
                            Box::new(|a, _, cx| {
                                a.settings.mono_font_size =
                                    (a.settings.mono_font_size + 0.5).clamp(10.5, 16.0);
                                a.apply_appearance_prefs(cx);
                            }),
                        )),
                ),
        )
        .child(pref_chk_row(
            "pr-sb-always",
            t("prefs.scrollbar_always"),
            sb_always,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.scrollbar_always_visible = !a.settings.scrollbar_always_visible;
                a.apply_appearance_prefs(cx);
            }),
        ))
        .child(pref_chk_row(
            "pr-dblclick-stages",
            t("prefs.double_click_stages"),
            app.settings.double_click_stages,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.double_click_stages = !a.settings.double_click_stages;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(div().h(px(1.0)).w_full().bg(border))
        .child(
            div()
                .text_xs()
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .text_color(fg)
                .child(t("prefs.default_perspective")),
        )
        .child(render_default_perspective(app, p, cx))
        .into_any_element()
}
