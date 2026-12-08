use super::model::SplitSideLine;
use super::palette::compute_split_block_palette;
use super::viewport_render::render_inline_line_input;
use crate::state::{HoveredGutterBlock, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::diff_gutter::SplitBlockKind;
use crate::ui::views::render_styled_code_text;
use gpui_kit::component::input::InputState;
use gpui_kit::{
    Context, Entity, Hsla, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    ParentElement, SharedString, Styled, div, prelude::FluentBuilder as _, px,
};
use pathfinder_core::PathFinderPalette;
use pathfinder_git::DiffLineKind;

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_side_line_cell(
    row_key: String,
    file_path: &str,
    item: &SplitSideLine,
    top_px: f32,
    scroll_x: f32,
    right_code_origin_x: f32,
    is_left: bool,
    prefix: &'static str,
    active_change_idx: Option<usize>,
    hovered: Option<&HoveredGutterBlock>,
    can_edit_right: bool,
    editing_line_input: Option<&Entity<InputState>>,
    word_wrap: bool,
    show_line_numbers: bool,
    line_no_w: f32,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let base_bg = color_to_hsla(p.editor_bg);
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let word_bg = color_to_hsla(if item.block_kind == Some(SplitBlockKind::Modified) {
        p.diff_modified_word_bg
    } else if is_left {
        p.diff_removed_word_bg
    } else {
        p.diff_inserted_word_bg
    });

    let pal = item.block_id.zip(item.block_kind).map(|(bid, kind)| {
        let act = hovered
            .filter(|h| h.prefix == prefix && h.block_id == bid)
            .map(|h| h.action);
        compute_split_block_palette(kind, active_change_idx == Some(bid), act, p)
    });
    let is_changed = matches!(
        item.line.kind,
        DiffLineKind::Addition | DiffLineKind::Deletion
    );
    let bg = match (is_changed, pal) {
        (true, Some(bp)) if is_left => bp.left_bg,
        (true, Some(bp)) => bp.right_bg,
        _ => base_bg,
    };
    let bar = match (is_changed, pal) {
        (true, Some(bp)) if is_left => bp.left_bar,
        (true, Some(bp)) => bp.right_bar,
        _ => gpui_kit::transparent_black(),
    };
    let text_fg = if !is_left && pal.is_some_and(|bp| bp.dim_right_delete) {
        color_to_hsla(p.error_fg)
    } else {
        fg
    };

    let seam_col = |seam: Option<(usize, SplitBlockKind)>| -> Option<Hsla> {
        seam.map(|(bid, kind)| {
            let act = hovered
                .filter(|h| h.prefix == prefix && h.block_id == bid)
                .map(|h| h.action);
            compute_split_block_palette(kind, active_change_idx == Some(bid), act, p).stroke
        })
    };
    let top_border =
        seam_col(item.seam_top).or_else(|| pal.filter(|_| item.is_start).map(|bp| bp.stroke));
    let bot_border =
        seam_col(item.seam_bottom).or_else(|| pal.filter(|_| item.is_end).map(|bp| bp.stroke));
    let no = if is_left {
        item.line.old_lineno.or(item.line.new_lineno)
    } else {
        item.line.new_lineno.or(item.line.old_lineno)
    }
    .map(|n| n.to_string())
    .unwrap_or_default();
    let target_line = item
        .line
        .new_lineno
        .or(item.line.old_lineno)
        .map(|n| n as usize);
    let is_inline = editing_line_input.is_some();
    let row_bg = if is_inline && !is_changed {
        color_to_hsla(if p.mode.is_dark() {
            p.list_hover_bg
        } else {
            p.quick_input_bg
        })
    } else {
        bg
    };
    let row_bar = if is_inline && !is_changed {
        color_to_hsla(p.focus_border)
    } else {
        bar
    };
    let line_no_fg = if is_inline {
        color_to_hsla(p.line_number_active_fg)
    } else {
        muted
    };

    let mut cell = div()
        .id(SharedString::from(row_key.clone()))
        .debug_selector(move || row_key)
        .absolute()
        .top(px(top_px))
        .left(px(0.0))
        .right(px(0.0))
        .h(px(item.height))
        .overflow_hidden()
        .flex()
        .bg(row_bg)
        .when_some(top_border, |e2, c| e2.border_t_1().border_color(c))
        .when_some(bot_border, |e2, c| e2.border_b_1().border_color(c));
    cell = if word_wrap || is_inline {
        cell.items_start()
    } else {
        cell.items_center()
    };
    if can_edit_right && !is_left && !is_inline {
        cell = cell.cursor_text().on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, evt: &MouseDownEvent, window, cx| {
                cx.stop_propagation();
                let click_x = (f32::from(evt.position.x) - right_code_origin_x + scroll_x).max(0.0);
                this.start_file_compare_edit_at_line_x(
                    target_line,
                    Some(click_x),
                    scroll_x,
                    window,
                    cx,
                );
            }),
        );
    }

    let code_el = if let Some(line_input) = editing_line_input {
        render_inline_line_input(line_input, fg, cx)
    } else {
        let styled = render_styled_code_text(
            file_path,
            &item.line.content,
            &item.line.inline_spans,
            text_fg,
            word_bg,
            word_wrap,
            p,
        );
        div()
            .flex_1()
            .min_w(px(0.0))
            .pr(px(6.0))
            .overflow_hidden()
            .child(if !word_wrap && scroll_x > 0.0 {
                div()
                    .ml(px(-scroll_x))
                    .whitespace_nowrap()
                    .child(styled)
                    .into_any_element()
            } else {
                styled.into_any_element()
            })
            .into_any_element()
    };

    cell.child(div().w(px(2.0)).h_full().flex_shrink_0().bg(row_bar))
        .when(show_line_numbers, |el| {
            el.child(
                div()
                    .w(px(line_no_w))
                    .pr(px(6.0))
                    .flex_shrink_0()
                    .line_height(px(18.0))
                    .text_right()
                    .text_color(line_no_fg)
                    .child(no),
            )
        })
        .when(!show_line_numbers, |el| {
            el.child(div().w(px(6.0)).flex_shrink_0())
        })
        .child(code_el)
        .into_any_element()
}
