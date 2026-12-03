use super::SplitDiffConfig;
use super::hunk_slice::render_hunk_body_slice;
use super::model::SplitDiffDoc;
use crate::state::{DIFF_HUNK_HEIGHT, PathFinderApp};
use crate::ui::views::file_compare::{render_fc_hunk_row, render_fc_info_row};
use crate::ui::working_tree::changes::{render_hunk_header_row, render_truncated_row};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::{
    Context, Entity, Hsla, InteractiveElement, IntoElement, KeyDownEvent, MouseButton,
    ParentElement, Styled, div, px,
};

pub(crate) fn render_inline_line_input(
    line_input: &Entity<InputState>,
    fg: Hsla,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let input = Input::new(line_input)
        .appearance(false)
        .bordered(false)
        .focus_bordered(false)
        .p_0()
        .w_full()
        .font_family("Consolas")
        .text_xs()
        .line_height(px(18.0))
        .text_color(fg);
    let input = Styled::h(input, px(18.0));
    div()
        .id("fc-right-editor")
        .debug_selector(|| "fc-right-editor".to_string())
        .flex_1()
        .min_w(px(0.0))
        .h(px(18.0))
        .pr(px(6.0))
        .overflow_hidden()
        .flex()
        .items_center()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_key_down(cx.listener(|this, evt: &KeyDownEvent, window, cx| {
            this.handle_file_compare_inline_key(evt, window, cx);
        }))
        .child(input)
        .into_any_element()
}

pub(super) struct SplitViewportMetrics {
    pub scroll_x: f32,
    pub scroll_y: f32,
    pub viewport_h: f32,
    pub bounds_x: f32,
    pub vw: f32,
    pub word_wrap: bool,
    pub show_line_numbers: bool,
}

/// Renders ONLY the visible hunks, headers, line slices, and Bezier connectors for the current viewport.
pub(crate) fn render_visible_split_viewport(
    doc: &SplitDiffDoc,
    m: SplitViewportMetrics,
    cfg: &SplitDiffConfig,
    this: &mut PathFinderApp,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let SplitViewportMetrics {
        scroll_x,
        scroll_y,
        viewport_h,
        bounds_x,
        vw,
        word_wrap,
        show_line_numbers,
    } = m;
    let gutter_w = crate::ui::views::diff_gutter::DIFF_GUTTER_WIDTH;
    let right_code_origin_x = bounds_x
        + ((vw - 12.0 - gutter_w) * 0.5).max(0.0)
        + gutter_w
        + 2.0
        + if show_line_numbers {
            cfg.line_no_w
        } else {
            6.0
        };
    let p = this.palette.clone();
    let cat = this.catalog.clone();
    let hovered = this.hovered_gutter_block.clone();
    let inline_input = cfg
        .editing_right_line
        .map(|_| this.file_compare_line_input.clone());
    let mut root = div()
        .size_full()
        .relative()
        .overflow_hidden()
        .font_family("Consolas")
        .text_xs();

    for hunk in &doc.hunks {
        let hunk_end = hunk.body_y_top + hunk.body_height;
        if hunk_end < scroll_y - 24.0 || hunk.y_top > scroll_y + viewport_h + 24.0 {
            continue;
        }
        if hunk.y_top + hunk.header_h >= scroll_y && hunk.y_top <= scroll_y + viewport_h {
            let hdr_el = if cfg.is_file_compare {
                render_fc_hunk_row(
                    hunk.h_idx,
                    hunk.h_idx,
                    &hunk.header,
                    hunk.is_untracked_file,
                    &cfg.scope,
                    &p,
                    &cat,
                    cx,
                )
            } else {
                render_hunk_header_row(
                    hunk.h_idx,
                    hunk.h_idx,
                    &hunk.header,
                    hunk.sel_count,
                    hunk.is_untracked_file,
                    &hunk.untracked_path,
                    cfg.interactive,
                    cfg.is_wt,
                    cfg.is_staged,
                    &p,
                    &cat,
                    cx,
                )
            };
            root = root.child(
                div()
                    .absolute()
                    .top(px(hunk.y_top - scroll_y))
                    .left(px(0.0))
                    .right(px(0.0))
                    .h(px(hunk.header_h))
                    .child(hdr_el),
            );
        }

        let vis_start = scroll_y.max(hunk.body_y_top);
        let vis_end = (scroll_y + viewport_h).min(hunk_end);
        if vis_end > vis_start {
            root = root.child(render_hunk_body_slice(
                hunk,
                vis_start - scroll_y,
                vis_end - vis_start,
                vis_start - hunk.body_y_top,
                scroll_x,
                right_code_origin_x,
                word_wrap,
                show_line_numbers,
                cfg,
                hovered.as_ref(),
                inline_input.as_ref(),
                &p,
                cx,
            ));
        }
    }

    if let Some(notice) = &doc.truncated_notice {
        let ny = (doc.total_height - DIFF_HUNK_HEIGHT).max(0.0);
        if ny + DIFF_HUNK_HEIGHT >= scroll_y && ny <= scroll_y + viewport_h {
            let notice_el = if cfg.is_file_compare {
                render_fc_info_row(999_999, notice, true, &p)
            } else {
                render_truncated_row(999_999, notice, &p)
            };
            root = root.child(
                div()
                    .absolute()
                    .top(px(ny - scroll_y))
                    .left(px(0.0))
                    .right(px(0.0))
                    .h(px(DIFF_HUNK_HEIGHT))
                    .child(notice_el),
            );
        }
    }

    root.into_any_element()
}
