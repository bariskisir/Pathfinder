use super::{IE_GUTTER_WIDTH, IndexEditorViewData};
use crate::foundation::{Catalog, PathFinderPalette};
use crate::state::{GutterHoverActionKind, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::diff_gutter::render_gutter_hover_hint;
use crate::ui::views::overview_ruler::OVERVIEW_RULER_WIDTH;
use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::{
    Context, FontWeight, InteractiveElement, IntoElement, MouseButton, ParentElement, StatefulInteractiveElement,
    Styled, div, prelude::FluentBuilder as _, px, rems,
};

#[allow(clippy::too_many_arguments)]
pub(super) fn render_top_header(
    data: &IndexEditorViewData,
    dirty: bool,
    total_changes: usize,
    active_change_idx: usize,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let fg = color_to_hsla(p.tab_active_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let title_bg = color_to_hsla(p.title_bar_bg);
    let panel_bg = color_to_hsla(p.panel_bg);
    let widget_bg = color_to_hsla(p.widget_bg);
    let hover = color_to_hsla(p.list_hover_bg);
    let hovered = data.doc.changes.get(active_change_idx);
    let has_prev = total_changes > 0 && active_change_idx > 0;
    let has_next = total_changes > 0 && active_change_idx + 1 < total_changes;
    let has_take_left = hovered.and_then(|c| c.left_block).is_some();
    let has_take_right = hovered.and_then(|c| c.right_block).is_some();

    let menu_item = |id: &'static str, label: String| {
        div()
            .id(id)
            .px(px(6.0))
            .py(px(2.0))
            .rounded(px(f32::from(p.control_radius_px)))
            .cursor_pointer()
            .text_xs()
            .text_color(fg)
            .hover(move |s| s.bg(hover))
            .child(label)
    };

    let menu_strip = div()
        .h(px(24.0))
        .w_full()
        .px(px(6.0))
        .bg(title_bg)
        .border_b_1()
        .border_color(border)
        .flex()
        .items_center()
        .gap(px(2.0))
        .child(
            menu_item("ie-menu-file", cat.t("menu.file").to_string())
                .on_click(cx.listener(|this, _, _, cx| this.save_index_editor(cx))),
        )
        .child(menu_item("ie-menu-edit", cat.t("menu.edit").to_string()).on_click(cx.listener(
            |this, _, w, cx| {
                this.start_index_editor_edit_at_line_x(None, None, 0.0, w, cx);
            },
        )))
        .child(
            menu_item("ie-menu-view", cat.t("menu.view").to_string())
                .on_click(cx.listener(|this, _, _, cx| this.navigate_index_editor_change(-1, cx))),
        )
        .child(
            menu_item("ie-menu-goto", cat.t("menu.goto").to_string())
                .on_click(cx.listener(|this, _, _, cx| this.navigate_index_editor_change(1, cx))),
        )
        .child(
            menu_item("ie-menu-window", cat.t("menu.window").to_string())
                .on_click(cx.listener(|this, _, _, cx| this.close_special_view(cx))),
        );

    let save_lbl = if dirty { format!("• {}", cat.t("common.save")) } else { cat.t("common.save").to_string() };
    let change_counter = if total_changes > 0 {
        let cur_s = (active_change_idx + 1).to_string();
        let tot_s = total_changes.to_string();
        cat.tf("compare.change_counter", &[("current", &cur_s), ("total", &tot_s)])
    } else {
        cat.t("compare.no_changes").to_string()
    };
    let toolbar = div()
        .h(px(48.0))
        .w_full()
        .px(px(8.0))
        .bg(panel_bg)
        .border_b_1()
        .border_color(border)
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(4.0))
                .child(
                    ie_tb_btn(
                        "ie-save",
                        IconName::Save,
                        save_lbl,
                        if dirty { accent } else { fg },
                        dirty,
                        dirty,
                        p,
                    )
                    .when(dirty, |el| el.on_click(cx.listener(|this, _, _, cx| this.save_index_editor(cx)))),
                )
                .child(
                    ie_tb_btn(
                        "ie-prev-change",
                        IconName::ArrowUp,
                        cat.t("index_editor.prev_change_short").to_string(),
                        fg,
                        has_prev,
                        false,
                        p,
                    )
                    .when(has_prev, |el| {
                        el.on_click(cx.listener(|this, _, _, cx| this.navigate_index_editor_change(-1, cx)))
                    }),
                )
                .child(
                    ie_tb_btn(
                        "ie-next-change",
                        IconName::ArrowDown,
                        cat.t("compare.next_change").to_string(),
                        fg,
                        has_next,
                        false,
                        p,
                    )
                    .when(has_next, |el| {
                        el.on_click(cx.listener(|this, _, _, cx| this.navigate_index_editor_change(1, cx)))
                    }),
                )
                .child(
                    ie_take_btn(
                        "ie-take-left",
                        IconName::ChevronRight,
                        cat.t("compare.take_left").to_string(),
                        has_take_left,
                        p,
                    )
                    .when(has_take_left, |el| {
                        el.on_click(cx.listener(|this, _, w, cx| this.index_editor_take_active_left(w, cx)))
                    }),
                )
                .child(
                    ie_take_btn(
                        "ie-take-right",
                        IconName::ChevronLeft,
                        cat.t("compare.take_right").to_string(),
                        has_take_right,
                        p,
                    )
                    .when(has_take_right, |el| {
                        el.on_click(cx.listener(|this, _, w, cx| {
                            this.index_editor_take_active_right(w, cx);
                        }))
                    }),
                ),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .flex()
                .items_center()
                .justify_center()
                .gap(px(8.0))
                .overflow_hidden()
                .child(
                    div()
                        .px(px(6.0))
                        .py(px(2.0))
                        .rounded(px(f32::from(p.control_radius_px)))
                        .bg(if total_changes > 0 { color_to_hsla(p.diff_hunk_bg) } else { widget_bg })
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(if total_changes > 0 { color_to_hsla(p.diff_hunk_fg) } else { muted })
                        .whitespace_nowrap()
                        .child(change_counter),
                ),
        )
        .child(
            div().flex().items_center().flex_shrink_0().gap(px(6.0)).child(
                div()
                    .id("ie-close")
                    .debug_selector(|| "ie-close".to_string())
                    .px(px(8.0))
                    .py(px(4.0))
                    .rounded(px(f32::from(p.control_radius_px)))
                    .cursor_pointer()
                    .text_xs()
                    .text_color(muted)
                    .hover(move |s| s.bg(hover).text_color(fg))
                    .on_click(cx.listener(|this, _, _, cx| this.close_special_view(cx)))
                    .child(cat.t("common.close").to_string()),
            ),
        );

    div().w_full().flex_shrink_0().flex().flex_col().child(menu_strip).child(toolbar)
}

#[path = "column_headers.rs"]
mod column_headers;
pub(super) use column_headers::render_index_col_headers;
#[path = "transfer_buttons.rs"]
mod transfer_buttons;
use transfer_buttons::ie_take_btn;
use transfer_buttons::ie_tb_btn;
