//! `Telemetry` preferences page.

use super::controls::pref_chk_row;
use super::controls::pref_section_heading;
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use gpui_kit::AnyElement;
use gpui_kit::Context;
use gpui_kit::IntoElement;
use gpui_kit::ParentElement;
use gpui_kit::Styled;
use gpui_kit::div;
use gpui_kit::px;
use pathfinder_core::PathFinderPalette;

pub(super) fn render(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> AnyElement {
    let cat = app.catalog.clone();
    let t = |key: &str| cat.t(key).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let enabled = app.settings.telemetry_enabled;

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .text_xs()
        .text_color(fg)
        .child(pref_section_heading(t("prefs.tree_telemetry"), p))
        .child(pref_chk_row(
            "pr-telemetry-enabled",
            t("prefs.telemetry_share"),
            enabled,
            p,
            cx,
            Box::new(|app, _, cx| {
                app.settings.telemetry_enabled = !app.settings.telemetry_enabled;
                app.persist_settings();
                cx.notify();
            }),
        ))
        .child(
            div()
                .w_full()
                .text_color(muted)
                .child(t("prefs.telemetry_description")),
        )
        .into_any_element()
}
