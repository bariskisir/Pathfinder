mod action_bar;
mod block_actions;
mod block_header;
mod cell;
mod columns;
mod header;
mod layout;
mod line_rows;

pub(crate) use layout::conflict_header_row_indices;

use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::overview_ruler::{compute_conflict_overview_ruler, render_overview_ruler};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::v_virtual_list;
use gpui_kit::{Context, InteractiveElement, IntoElement, ParentElement, Styled, div, px};
use pathfinder_git::{ConflictBlock, ConflictDocument};
use std::rc::Rc;

/// Full-Screen 3-Pane Side-by-Side Conflict Solver (`Ours | Merged Result | Theirs`)
/// sharing the exact unified header, column-header, and virtualized code layout of File Compare.
pub fn render_conflict_solver(
    app: &mut PathFinderApp,
    doc: ConflictDocument,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let p = app.palette.clone();
    let cat = app.catalog.clone();
    let bg = color_to_hsla(p.editor_bg);

    let word_wrap = app.settings.diff_word_wrap;
    let scroll_handle = app.conflict_solver_scroll_handle.clone();
    if app.conflict_overview_ruler.total_rows == 0 && !doc.blocks.is_empty() {
        app.conflict_overview_ruler = Rc::new(compute_conflict_overview_ruler(&doc));
    }
    let ruler_model = app.conflict_overview_ruler.clone();

    let total_conflicts = doc.total_conflicts();
    let unresolved = doc.unresolved_count();
    let active_conflict_idx = if total_conflicts == 0 {
        0
    } else {
        app.conflict_current_idx.min(total_conflicts - 1)
    };

    let (first_ours_lbl, first_theirs_lbl) = doc
        .blocks
        .iter()
        .find_map(|b| {
            if let ConflictBlock::Conflict {
                ours_label,
                theirs_label,
                ..
            } = b
            {
                Some((ours_label.clone(), theirs_label.clone()))
            } else {
                None
            }
        })
        .unwrap_or_default();

    let layout = layout::build_conflict_layout(&doc, word_wrap);
    let top_header = header::render_top_header(
        &doc.path,
        total_conflicts,
        unresolved,
        active_conflict_idx,
        word_wrap,
        &p,
        &cat,
        cx,
    );
    let col_headers =
        columns::render_col_headers(&first_ours_lbl, &first_theirs_lbl, unresolved, &p, &cat);

    let rows_rc = Rc::new(layout.rows);
    let row_sizes_rc = Rc::new(layout.row_sizes);
    let file_path_rc = Rc::new(doc.path.clone());

    let vlist = v_virtual_list(
        cx.entity().clone(),
        "conflict-solver-vlist",
        row_sizes_rc,
        move |this, range, _window, cx| {
            let show_line_numbers = this.settings.show_line_numbers;
            let p = this.palette.clone();
            let cat_v = this.catalog.clone();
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
                        ordinal,
                        ours,
                        merged,
                        theirs,
                        is_resolved,
                        row_h,
                    } => line_rows::render_conflict_line_row(
                        idx,
                        &file_path_rc,
                        ours.as_ref().map(|(n, s)| (*n, s.as_str())),
                        merged.as_ref().map(|(n, s)| (*n, s.as_str())),
                        theirs.as_ref().map(|(n, s)| (*n, s.as_str())),
                        *is_resolved,
                        *ordinal == active_conflict_idx,
                        *row_h,
                        word_wrap,
                        show_line_numbers,
                        &p,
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
        &ruler_model,
        (total_conflicts > 0).then_some(active_conflict_idx),
        &p,
        |this, target_row, conflict_idx, cx| {
            this.jump_to_conflict_marker(target_row, conflict_idx, cx);
        },
        cx,
    );

    div()
        .id("conflict-solver-view")
        .debug_selector(|| "conflict-solver-view".to_string())
        .size_full()
        .flex()
        .flex_col()
        .bg(bg)
        .child(top_header)
        .child(col_headers)
        .child(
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
                        .child(vlist)
                        .vertical_scrollbar(&scroll_handle),
                )
                .child(ruler),
        )
}
