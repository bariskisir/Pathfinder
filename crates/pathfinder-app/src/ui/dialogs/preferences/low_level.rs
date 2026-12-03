use super::low_level_props::build_low_level_props;
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, secondary_btn};
use gpui_kit::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::{AppSettings, PathFinderPalette};

pub(super) fn render(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> AnyElement {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let hover = color_to_hsla(p.list_hover_bg);

    let query = app.modal_input_1.read(cx).value().trim().to_lowercase();
    let props = build_low_level_props(&app.settings);

    let mut table = div()
        .id("prefs-lowlevel-table")
        .debug_selector(|| "prefs-lowlevel-table".to_string())
        .w_full()
        .border_1()
        .border_color(border)
        .rounded(px(4.0))
        .flex()
        .flex_col();

    for (idx, row) in props.into_iter().enumerate() {
        if !query.is_empty() && !row.key.to_lowercase().contains(&query) {
            continue;
        }
        let clickable = row.toggle.is_some();
        let mut line = div()
            .id(SharedString::from(format!("ll-prop-{idx}")))
            .w_full()
            .h(px(24.0))
            .px(px(8.0))
            .border_b_1()
            .border_color(border)
            .flex()
            .items_center()
            .justify_between()
            .font_family("Consolas")
            .text_xs()
            .child(div().text_color(fg).child(row.key))
            .child(
                div()
                    .text_color(if clickable { accent } else { muted })
                    .child(row.val),
            );
        if let Some(toggle) = row.toggle {
            line = line
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .on_click(cx.listener(move |this, _, _, cx| toggle(this, cx)));
        }
        table = table.child(line);
    }

    div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(
            div()
                .text_xs()
                .text_color(muted)
                .child(t("prefs.low_level_hint")),
        )
        .child(modal_field(
            t("prefs.low_level_filter"),
            &app.modal_input_1,
            muted,
        ))
        .child(table)
        .child(div().flex().justify_end().child(secondary_btn(
            "ll-reset-all",
            t("prefs.low_level_reset"),
            p,
            cx,
            Box::new(|a, _, cx| {
                let open = a.settings.open_tabs.clone();
                let recent = a.settings.recent_repos.clone();
                a.settings = AppSettings::default();
                a.settings.open_tabs = open;
                a.settings.recent_repos = recent;
                a.apply_appearance_prefs(cx);
            }),
        )))
        .into_any_element()
}
