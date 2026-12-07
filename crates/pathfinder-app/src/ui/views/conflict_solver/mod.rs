mod action_bar;
mod block_actions;
mod block_header;
mod body;
mod cell;
mod columns;
mod edit_body;
mod gutters;
mod header;
mod layout;
mod line_rows;
mod styles;

pub(crate) use layout::conflict_header_row_indices;

use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::overview_ruler::compute_conflict_overview_ruler;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, Styled, div,
    prelude::FluentBuilder as _,
};
use pathfinder_git::{ConflictBlock, ConflictDocument};
use std::rc::Rc;

/// Full-Screen 3-Pane Side-by-Side Conflict Solver (`Ours | Merged Result | Theirs`)
/// with block resolution actions, manual result editing, multi-file switcher, and overview ruler.
pub fn render_conflict_solver(
    app: &mut PathFinderApp,
    doc: ConflictDocument,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let p = app.palette.clone();
    let cat = app.catalog.clone();
    let bg = color_to_hsla(p.editor_bg);

    let word_wrap = app.settings.diff_word_wrap;
    let manual_edit = app.conflict_manual_edit;
    let scroll_handle = app.conflict_solver_scroll_handle.clone();
    let conflict_paths = app
        .active_tab()
        .map(|t| t.status.conflict_paths())
        .unwrap_or_default();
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

    let top_header = header::render_top_header(
        &doc.path,
        total_conflicts,
        unresolved,
        active_conflict_idx,
        word_wrap,
        manual_edit,
        app.hovered_gutter_block.as_ref(),
        &p,
        &cat,
        cx,
    );
    let files_bar = edit_body::render_conflict_files_bar(&doc.path, &conflict_paths, &p, cx);
    let col_headers =
        columns::render_col_headers(&first_ours_lbl, &first_theirs_lbl, unresolved, &p, &cat);

    let body_el = if manual_edit {
        edit_body::render_manual_edit_body(app, &doc, word_wrap, &p, cx)
    } else {
        let layout_data = layout::build_conflict_layout(&doc, word_wrap);
        body::render_conflict_vlist_body(
            layout_data,
            doc.path,
            total_conflicts,
            active_conflict_idx,
            word_wrap,
            &ruler_model,
            scroll_handle,
            &p,
            cx,
        )
    };

    div()
        .id("conflict-solver-view")
        .debug_selector(|| "conflict-solver-view".to_string())
        .size_full()
        .flex()
        .flex_col()
        .bg(bg)
        .child(top_header)
        .when_some(files_bar, gpui_kit::ParentElement::child)
        .child(col_headers)
        .child(body_el)
}
