use crate::theme_bridge::color_to_hsla;
use crate::ui::views::diff_gutter::DIFF_GUTTER_WIDTH;
use crate::ui::views::overview_ruler::OVERVIEW_RULER_WIDTH;
use gpui_kit::{Hsla, IntoElement, ParentElement, Styled, div, px};
use pathfinder_core::{Catalog, PathFinderPalette};

fn pane_col_header(title: String, dot: Hsla, fg: Hsla) -> impl IntoElement {
    div()
        .flex_1()
        .min_w(px(0.0))
        .h_full()
        .px(px(10.0))
        .flex()
        .items_center()
        .gap(px(6.0))
        .overflow_hidden()
        .child(
            div()
                .w(px(8.0))
                .h(px(8.0))
                .rounded(px(4.0))
                .flex_shrink_0()
                .bg(dot),
        )
        .child(
            div()
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .text_color(fg)
                .overflow_hidden()
                .whitespace_nowrap()
                .child(title),
        )
}

pub(super) fn render_col_headers(
    first_ours_lbl: &str,
    first_theirs_lbl: &str,
    unresolved: usize,
    p: &PathFinderPalette,
    cat: &Catalog,
) -> impl IntoElement + use<> {
    let fg = color_to_hsla(p.editor_fg);
    let border = color_to_hsla(p.border);
    let panel_bg = color_to_hsla(p.panel_bg);

    let ours_col_title = if first_ours_lbl.is_empty() {
        cat.t("conflict.ours_pane").to_string()
    } else {
        format!("{} · {first_ours_lbl}", cat.t("conflict.ours_pane"))
    };
    let merged_col_title = cat.t("conflict.merged_pane").to_string();
    let theirs_col_title = if first_theirs_lbl.is_empty() {
        cat.t("conflict.theirs_pane").to_string()
    } else {
        format!("{} · {first_theirs_lbl}", cat.t("conflict.theirs_pane"))
    };

    let ours_accent = color_to_hsla(p.merge_current_header_bg);
    let theirs_accent = color_to_hsla(p.graph_ref_remote);
    let merged_accent = if unresolved > 0 {
        color_to_hsla(p.git_conflict)
    } else {
        color_to_hsla(p.gutter_added)
    };

    let spacer = |b: Hsla, bg: Hsla| {
        div()
            .w(px(DIFF_GUTTER_WIDTH))
            .h_full()
            .flex_shrink_0()
            .border_x_1()
            .border_color(b)
            .bg(bg)
    };

    div()
        .h(px(26.0))
        .w_full()
        .pr(px(OVERVIEW_RULER_WIDTH))
        .flex()
        .items_center()
        .bg(panel_bg)
        .border_b_1()
        .border_color(border)
        .text_xs()
        .child(pane_col_header(ours_col_title, ours_accent, fg))
        .child(spacer(border, panel_bg))
        .child(pane_col_header(merged_col_title, merged_accent, fg))
        .child(spacer(border, panel_bg))
        .child(pane_col_header(theirs_col_title, theirs_accent, fg))
}
