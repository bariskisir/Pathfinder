use crate::foundation::{Catalog, PathFinderPalette};
use crate::state::{DIFF_CODE_LINE_HEIGHT, DIFF_HUNK_HEIGHT, DIFF_LINE_HEIGHT, DiffExpandTarget, PathFinderApp};
use crate::theme_bridge::{CODE_FONT_SIZE_REMS, active_mono_font_family, color_to_hsla};
use crate::ui::views::diff_gutter::DIFF_GUTTER_WIDTH;
use gpui_kit::{
    Context, Hsla, InteractiveElement, IntoElement, ParentElement, SharedString, StatefulInteractiveElement,
    Styled, div, prelude::FluentBuilder as _, px, rems,
};

fn hidden_band_colors(p: &PathFinderPalette) -> (Hsla, Hsla, Hsla, Hsla) {
    let editor_bg = color_to_hsla(p.editor_bg);
    let band_bg = color_to_hsla(if p.mode.is_dark() { p.diff_hunk_bg } else { p.panel_bg });
    let hover_bg = color_to_hsla(p.list_hover_bg);
    let mut gutter_border = color_to_hsla(p.border);
    gutter_border.a = if p.mode.is_dark() { 0.75 } else { 0.65 };
    (editor_bg, band_bg, hover_bg, gutter_border)
}

#[allow(clippy::too_many_arguments)]
fn render_hidden_band(
    band_id: String,
    show_id: String,
    hidden_count: u32,
    expand_target: Option<DiffExpandTarget>,
    gap_idx: usize,
    band_bg: Hsla,
    hover_bg: Hsla,
    muted: Hsla,
    fg: Hsla,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let count_s = hidden_count.to_string();
    let hidden_lbl = format!("▲ {}", cat.tf("changes.lines_hidden", &[("count", &count_s)]));
    let show_lbl = format!("▲ {}", cat.t("changes.show_context"));
    let dbg_band = band_id.clone();
    let dbg_show = show_id.clone();

    let mut band = div()
        .id(SharedString::from(band_id))
        .debug_selector(move || dbg_band)
        .flex_1()
        .min_w(px(0.0))
        .h_full()
        .px(px(4.0))
        .bg(band_bg)
        .overflow_hidden()
        .whitespace_nowrap()
        .flex()
        .items_center()
        .gap(px(10.0))
        .font_family(active_mono_font_family())
        .text_size(rems(CODE_FONT_SIZE_REMS))
        .line_height(px(DIFF_CODE_LINE_HEIGHT))
        .text_color(muted)
        .child(hidden_lbl);

    if let Some(target) = expand_target {
        band = band
            .cursor_pointer()
            .hover(move |s| s.bg(hover_bg).text_color(fg))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.expand_diff_hidden_gap(target, gap_idx, cx);
            }))
            .child(
                div()
                    .id(SharedString::from(show_id))
                    .debug_selector(move || dbg_show)
                    .px(px(3.0))
                    .rounded(px(2.0))
                    .child(show_lbl),
            );
    }

    band.into_any_element()
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_split_hidden_gap_row(
    prefix: &'static str,
    gap_idx: usize,
    hidden_count: u32,
    show_line_numbers: bool,
    line_no_w: f32,
    expand_target: Option<DiffExpandTarget>,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let (editor_bg, band_bg, hover_bg, gutter_border) = hidden_band_colors(p);
    let muted = color_to_hsla(p.muted_fg);
    let fg = color_to_hsla(p.editor_fg);

    let left_band = render_hidden_band(
        format!("{prefix}-gap-left-{gap_idx}"),
        format!("{prefix}-gap-show-{gap_idx}"),
        hidden_count,
        expand_target,
        gap_idx,
        band_bg,
        hover_bg,
        muted,
        fg,
        cat,
        cx,
    );
    let right_band = render_hidden_band(
        format!("{prefix}-gap-right-{gap_idx}"),
        format!("{prefix}-gap-show-r-{gap_idx}"),
        hidden_count,
        expand_target,
        gap_idx,
        band_bg,
        hover_bg,
        muted,
        fg,
        cat,
        cx,
    );

    let side_pane = |band: gpui_kit::AnyElement| {
        div()
            .flex_1()
            .min_w(px(0.0))
            .h_full()
            .overflow_hidden()
            .flex()
            .items_center()
            .bg(editor_bg)
            .child(div().w(px(2.0)).h_full().flex_shrink_0())
            .when(show_line_numbers, |el| el.child(div().w(px(line_no_w)).h_full().flex_shrink_0()))
            .when(!show_line_numbers, |el| el.child(div().w(px(6.0)).h_full().flex_shrink_0()))
            .child(band)
    };

    let row_dbg = format!("{prefix}-gap-row-{gap_idx}");
    let center_dbg = format!("{prefix}-gap-center-{gap_idx}");
    let center_gutter = div()
        .id(SharedString::from(center_dbg.clone()))
        .debug_selector(move || center_dbg)
        .w(px(DIFF_GUTTER_WIDTH))
        .h_full()
        .flex_shrink_0()
        .bg(editor_bg)
        .border_l_1()
        .border_r_1()
        .border_color(gutter_border);

    div()
        .id(SharedString::from(row_dbg.clone()))
        .debug_selector(move || row_dbg)
        .w_full()
        .h(px(DIFF_LINE_HEIGHT))
        .overflow_hidden()
        .flex()
        .items_stretch()
        .child(side_pane(left_band))
        .child(center_gutter)
        .child(side_pane(right_band))
        .into_any_element()
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_unified_hidden_gap_row(
    gap_idx: usize,
    hidden_count: u32,
    show_line_numbers: bool,
    expand_target: Option<DiffExpandTarget>,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let (editor_bg, band_bg, hover_bg, _) = hidden_band_colors(p);
    let muted = color_to_hsla(p.muted_fg);
    let fg = color_to_hsla(p.editor_fg);

    let band = render_hidden_band(
        format!("uni-gap-band-{gap_idx}"),
        format!("uni-gap-show-{gap_idx}"),
        hidden_count,
        expand_target,
        gap_idx,
        band_bg,
        hover_bg,
        muted,
        fg,
        cat,
        cx,
    );

    let row_dbg = format!("uni-gap-row-{gap_idx}");
    div()
        .id(SharedString::from(row_dbg.clone()))
        .debug_selector(move || row_dbg)
        .h(px(DIFF_LINE_HEIGHT))
        .w_full()
        .pr(px(12.0))
        .bg(editor_bg)
        .overflow_hidden()
        .flex()
        .items_center()
        .child(div().w(px(3.0)).h_full().flex_shrink_0())
        .when(show_line_numbers, |el| el.child(div().w(px(80.0)).h_full().flex_shrink_0()))
        .child(div().w(px(14.0)).h_full().flex_shrink_0())
        .child(band)
        .into_any_element()
}

pub(crate) fn render_truncated_row(idx: usize, text: &str, p: &PathFinderPalette) -> gpui_kit::AnyElement {
    div()
        .id(SharedString::from(format!("diff-trunc-{idx}")))
        .h(px(DIFF_HUNK_HEIGHT))
        .w_full()
        .px(px(10.0))
        .flex()
        .items_center()
        .bg(color_to_hsla(p.status_bar_warning_bg))
        .text_color(color_to_hsla(p.status_bar_warning_fg))
        .text_xs()
        .child(text.to_string())
        .into_any_element()
}
