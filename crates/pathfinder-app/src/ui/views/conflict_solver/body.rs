use super::{block_header, layout, line_rows};
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::overview_ruler::{OverviewRulerModel, render_overview_ruler};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{VirtualListScrollHandle, v_virtual_list};
use gpui_kit::{
    Context, InteractiveElement, IntoElement, MouseButton, ParentElement, Styled, div, px,
};
use pathfinder_core::PathFinderPalette;
use std::rc::Rc;

#[allow(clippy::too_many_arguments)]
pub(super) fn render_conflict_vlist_body(
    layout_data: layout::ConflictLayout,
    doc_path: String,
    total_conflicts: usize,
    active_conflict_idx: usize,
    word_wrap: bool,
    ruler_model: &OverviewRulerModel,
    scroll_handle: VirtualListScrollHandle,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let bg = color_to_hsla(p.editor_bg);
    let rows_rc = Rc::new(layout_data.rows);
    let row_sizes_rc = Rc::new(layout_data.row_sizes);
    let file_path_rc = Rc::new(doc_path);

    let vlist = v_virtual_list(
        cx.entity().clone(),
        "conflict-solver-vlist",
        row_sizes_rc,
        move |this, range, _window, cx| {
            let show_line_numbers = this.settings.show_line_numbers;
            let p = this.palette.clone();
            let cat_v = this.catalog.clone();
            let hovered = this.hovered_gutter_block.clone();
            let end = range.end.min(rows_rc.len());
            let mut out = Vec::with_capacity(end.saturating_sub(range.start));

            for (idx, row) in rows_rc.iter().enumerate().take(end).skip(range.start) {
                let row_el = match row {
                    layout::ConflictVirtualRow::ContextLine {
                        ours_no,
                        merged_no,
                        theirs_no,
                        text,
                        row_h,
                    } => line_rows::render_context_line_row(
                        idx,
                        &file_path_rc,
                        *ours_no,
                        *merged_no,
                        *theirs_no,
                        text,
                        *row_h,
                        word_wrap,
                        show_line_numbers,
                        &p,
                    ),
                    layout::ConflictVirtualRow::ConflictHeader {
                        block_id,
                        ordinal,
                        has_base,
                        resolution,
                    } => block_header::render_conflict_header_row(
                        *block_id,
                        *ordinal,
                        *has_base,
                        resolution,
                        *ordinal == active_conflict_idx,
                        &p,
                        &cat_v,
                        cx,
                    ),
                    layout::ConflictVirtualRow::ConflictLine {
                        block_id,
                        is_block_start,
                        is_block_end,
                        ordinal,
                        ours,
                        merged,
                        theirs,
                        is_resolved,
                        row_h,
                    } => line_rows::render_conflict_line_row(
                        idx,
                        *block_id,
                        *is_block_start,
                        *is_block_end,
                        &file_path_rc,
                        ours.as_ref().map(|(n, s)| (*n, s.as_str())),
                        merged.as_ref().map(|(n, s)| (*n, s.as_str())),
                        theirs.as_ref().map(|(n, s)| (*n, s.as_str())),
                        *is_resolved,
                        *ordinal == active_conflict_idx,
                        hovered.as_ref(),
                        *row_h,
                        word_wrap,
                        show_line_numbers,
                        &p,
                        cx,
                    ),
                };
                out.push(row_el);
            }
            out
        },
    )
    .track_scroll(&scroll_handle);

    let ruler = render_overview_ruler(
        "conflict-solver-overview-ruler",
        "cs-ruler-marker",
        ruler_model,
        (total_conflicts > 0).then_some(active_conflict_idx),
        p,
        |this, target_row, conflict_idx, cx| {
            this.jump_to_conflict_marker(target_row, conflict_idx, cx);
        },
        cx,
    );

    div()
        .id("conflict-solver-body-wrap")
        .flex_1()
        .w_full()
        .overflow_hidden()
        .flex()
        .bg(bg)
        .child(
            div()
                .id("conflict-solver-scroll-area")
                .relative()
                .flex_1()
                .min_w(px(0.0))
                .h_full()
                .overflow_hidden()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, w, cx| this.focus_special_view_root(w, cx)),
                )
                .child(vlist)
                .vertical_scrollbar(&scroll_handle),
        )
        .child(ruler)
        .into_any_element()
}
