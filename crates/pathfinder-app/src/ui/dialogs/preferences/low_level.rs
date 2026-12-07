//! `Low-level Properties` preferences page with live filtering, boolean toggling,
//! inline value editing, and per-property / global reset.

use super::low_level_props::apply_low_level_value;
use super::low_level_props::build_low_level_props;
use crate::state::{ColumnResizeTarget, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::col_resize_handle;
use crate::ui::widgets::modal_field;
use crate::ui::widgets::primary_btn;
use crate::ui::widgets::secondary_btn;
use gpui_kit::AnyElement;
use gpui_kit::Context;
use gpui_kit::FontWeight;
use gpui_kit::InteractiveElement;
use gpui_kit::IntoElement;
use gpui_kit::ParentElement;
use gpui_kit::SharedString;
use gpui_kit::StatefulInteractiveElement;
use gpui_kit::Styled;
use gpui_kit::div;
use gpui_kit::px;
use pathfinder_core::AppSettings;
use pathfinder_core::LOW_LEVEL_PROPERTIES;
use pathfinder_core::LowLevelValueKind;
use pathfinder_core::PathFinderPalette;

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
    let sel_bg = color_to_hsla(p.list_active_selection_bg);
    let sel_fg = color_to_hsla(p.list_active_selection_fg);
    let sidebar_bg = color_to_hsla(p.sidebar_bg);

    let query = app
        .prefs_low_level_filter_input
        .read(cx)
        .value()
        .trim()
        .to_lowercase();
    let all_props = build_low_level_props(&app.settings);
    let total_count = all_props.len();
    let filtered: Vec<_> = all_props
        .into_iter()
        .filter(|row| {
            query.is_empty()
                || row.key.to_lowercase().contains(&query)
                || row.val.to_lowercase().contains(&query)
        })
        .collect();
    let matched_count = filtered.len();
    let selected_key = app.prefs_low_level_selected_key.clone();
    let key_w = app.column_width(ColumnResizeTarget::PrefsLowLevelKey);
    let active_drag = app.active_col_resize.map(|d| d.target);

    let mut table = div()
        .id("prefs-lowlevel-table")
        .debug_selector(|| "prefs-lowlevel-table".to_string())
        .w_full()
        .border_1()
        .border_color(border)
        .rounded(px(4.0))
        .flex()
        .flex_col()
        .child(
            div()
                .h(px(23.0))
                .px(px(8.0))
                .bg(sidebar_bg)
                .border_b_1()
                .border_color(border)
                .flex()
                .items_center()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(muted)
                .child(
                    div()
                        .w(px(key_w))
                        .flex_shrink_0()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .child(format!(
                            "{} ({matched_count}/{total_count})",
                            t("prefs.low_level_col_property")
                        )),
                )
                .child(col_resize_handle(
                    "col-resize-ll-key",
                    ColumnResizeTarget::PrefsLowLevelKey,
                    active_drag == Some(ColumnResizeTarget::PrefsLowLevelKey),
                    p,
                    cx,
                ))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .child(t("prefs.low_level_col_value")),
                ),
        );

    for (idx, row) in filtered.into_iter().enumerate() {
        let is_sel = selected_key.as_deref() == Some(row.key);
        let key_str = row.key;
        let def_str = row.default_val;
        let val_disp = row.val.clone();
        let val_click = row.val.clone();
        let kind = row.kind;
        let modified = row.is_modified;

        let line = div()
            .id(SharedString::from(format!("ll-prop-{idx}")))
            .w_full()
            .h(px(23.0))
            .px(px(8.0))
            .border_b_1()
            .border_color(border.opacity(0.45))
            .flex()
            .items_center()
            .gap(px(7.0))
            .font_family("Consolas")
            .text_xs()
            .cursor_pointer()
            .bg(if is_sel {
                sel_bg
            } else {
                gpui_kit::transparent_black()
            })
            .hover(move |s| if is_sel { s.bg(sel_bg) } else { s.bg(hover) })
            .on_click(cx.listener(move |this, _, w, cx| {
                this.prefs_low_level_selected_key = Some(key_str.to_string());
                if kind == LowLevelValueKind::Bool {
                    let toggled = if val_click.eq_ignore_ascii_case("true") {
                        "false"
                    } else {
                        "true"
                    };
                    this.prefs_low_level_value_input
                        .update(cx, |s, cx| s.set_value(toggled, w, cx));
                    apply_low_level_value(this, key_str, def_str, toggled.to_string(), cx);
                } else {
                    this.prefs_low_level_value_input
                        .update(cx, |s, cx| s.set_value(val_click.clone(), w, cx));
                    cx.notify();
                }
            }))
            .child(
                div()
                    .w(px(key_w))
                    .flex_shrink_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .font_weight(if modified {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::NORMAL
                    })
                    .text_color(if is_sel { sel_fg } else { fg })
                    .child(row.key),
            )
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_color(if is_sel {
                        sel_fg
                    } else if modified {
                        accent
                    } else {
                        muted
                    })
                    .child(if val_disp.is_empty() {
                        "∅".to_string()
                    } else {
                        val_disp
                    }),
            );
        table = table.child(line);
    }

    let edit_bar = div()
        .flex()
        .items_end()
        .gap(px(6.0))
        .child(div().flex_1().child(modal_field(
            selected_key.unwrap_or_else(|| t("prefs.low_level_col_value")),
            &app.prefs_low_level_value_input,
            muted,
        )))
        .child(primary_btn(
            "ll-set-val",
            t("common.apply"),
            p,
            cx,
            Box::new(|a, _, cx| {
                if let Some(key) = a.prefs_low_level_selected_key.clone()
                    && let Some(spec) = LOW_LEVEL_PROPERTIES.iter().find(|s| s.key == key)
                {
                    let val = a.prefs_low_level_value_input.read(cx).value().to_string();
                    apply_low_level_value(a, spec.key, spec.default_value, val, cx);
                }
            }),
        ))
        .child(secondary_btn(
            "ll-reset-one",
            t("common.reset"),
            p,
            cx,
            Box::new(|a, w, cx| {
                if let Some(key) = a.prefs_low_level_selected_key.clone()
                    && let Some(spec) = LOW_LEVEL_PROPERTIES.iter().find(|s| s.key == key)
                {
                    a.prefs_low_level_value_input
                        .update(cx, |s, cx| s.set_value(spec.default_value, w, cx));
                    apply_low_level_value(
                        a,
                        spec.key,
                        spec.default_value,
                        spec.default_value.to_string(),
                        cx,
                    );
                }
            }),
        ))
        .child(secondary_btn(
            "ll-reset-all",
            t("prefs.low_level_reset"),
            p,
            cx,
            Box::new(|a, w, cx| {
                let open = a.settings.open_tabs.clone();
                let recent = a.settings.recent_repos.clone();
                a.settings = AppSettings::default();
                a.settings.open_tabs = open;
                a.settings.recent_repos = recent;
                a.prefs_low_level_selected_key = None;
                a.prefs_low_level_value_input
                    .update(cx, |s, cx| s.set_value("", w, cx));
                a.apply_appearance_prefs(cx);
            }),
        ));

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
            &app.prefs_low_level_filter_input,
            muted,
        ))
        .child(edit_bar)
        .child(table)
        .into_any_element()
}
