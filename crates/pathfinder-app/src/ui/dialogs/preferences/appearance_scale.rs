use super::controls::pref_pill;
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use gpui_kit::component::slider::Slider;
use gpui_kit::{Context, InteractiveElement, IntoElement, ParentElement, Styled, div, px};
use pathfinder_core::PathFinderPalette;

/// Renders the UI Scale slider (`75%..=300%`, `5%` step, `100%` default) directly beneath Theme.
pub(super) fn render_ui_scale_control(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let cat = app.catalog.clone();
    let fg = color_to_hsla(p.editor_fg);
    let accent = color_to_hsla(p.accent_blue);
    let pct = app.settings.normalized_ui_scale_percent();

    div()
        .id("pref-ui-scale-section")
        .debug_selector(|| "pref-ui-scale-section".to_string())
        .w_full()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(
            div()
                .w_full()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            div()
                                .text_xs()
                                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                .text_color(fg)
                                .child(cat.t("prefs.ui_scale_heading").to_string()),
                        )
                        .child(
                            div()
                                .id("pref-ui-scale-value")
                                .debug_selector(|| "pref-ui-scale-value".to_string())
                                .text_xs()
                                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                .text_color(accent)
                                .child(format!("{pct}%")),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(4.0))
                        .child(pref_pill(
                            "pr-scale-dec",
                            "−",
                            false,
                            p,
                            cx,
                            Box::new(|a, w, cx| {
                                let next =
                                    a.settings.normalized_ui_scale_percent().saturating_sub(5);
                                a.set_ui_scale_percent(next, Some(w), cx);
                            }),
                        ))
                        .child(pref_pill(
                            "pr-scale-reset",
                            "100%",
                            pct == 100,
                            p,
                            cx,
                            Box::new(|a, w, cx| {
                                a.set_ui_scale_percent(100, Some(w), cx);
                            }),
                        ))
                        .child(pref_pill(
                            "pr-scale-inc",
                            "+",
                            false,
                            p,
                            cx,
                            Box::new(|a, w, cx| {
                                let next =
                                    a.settings.normalized_ui_scale_percent().saturating_add(5);
                                a.set_ui_scale_percent(next, Some(w), cx);
                            }),
                        )),
                ),
        )
        .child(
            div()
                .id("pref-ui-scale-slider")
                .debug_selector(|| "pref-ui-scale-slider".to_string())
                .w_full()
                .px(px(2.0))
                .child(Slider::new(&app.ui_scale_slider).horizontal()),
        )
}
