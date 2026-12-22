mod body;
mod header;
mod model;
mod row;

pub use model::{IeChangeKind, IndexEditorDoc};
pub(crate) use model::{build_index_editor_doc, compute_index_editor_ruler, splice_index_lines};

use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::overview_ruler::OverviewRulerModel;
use gpui_kit::{Context, InteractiveElement, IntoElement, ParentElement, Styled, Window, div};
use std::rc::Rc;

pub(super) const IE_GUTTER_WIDTH: f32 = 34.0;

pub(crate) struct IndexEditorViewData {
    pub path: String,
    pub initial_index: Option<String>,
    pub head_raw: String,
    pub wt_raw: String,
    pub doc: Rc<IndexEditorDoc>,
    pub current_change_idx: usize,
    pub overview_ruler: Rc<OverviewRulerModel>,
}

/// Synchronized 3-Pane Index Editor (`Repository (HEAD)` | `Index` | `Working Tree`)
/// with word-level diff highlights, per-hunk `»`/`«` connectors, inline center-pane editing,
/// overview ruler, and status bar.
pub(crate) fn render_index_editor(
    app: &mut PathFinderApp,
    data: IndexEditorViewData,
    window: &mut Window,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let p = app.palette.clone();
    let cat = app.catalog.clone();
    let bg = color_to_hsla(p.editor_bg);

    let live_index = app.code_editor_input.read(cx).value().to_string();
    let dirty = live_index.as_str() != data.initial_index.as_deref().unwrap_or("");
    let total_changes = data.doc.changes.len();
    let active_change_idx = if total_changes == 0 {
        0
    } else {
        data.current_change_idx.min(total_changes - 1)
    };

    let (active_line, active_col) = if let Some(edit_idx) = app.index_editor_editing_line {
        let col = app
            .index_editor_line_input
            .read(cx)
            .cursor_position()
            .character
            + 1;
        (edit_idx + 1, col as usize)
    } else if let Some(ch) = data.doc.changes.get(active_change_idx) {
        (ch.index_line_1based, 1)
    } else {
        (1, 1)
    };

    let top_header =
        header::render_top_header(&data, dirty, total_changes, active_change_idx, &p, &cat, cx);
    let col_headers = header::render_index_col_headers(&data, dirty, &p, &cat, cx);
    let body_el = body::render_index_editor_body(app, &data, active_change_idx, &p, window, cx);
    let status_bar = body::render_status_bar(&data.path, active_line, active_col, &p, &cat);

    div()
        .id("index-editor-view")
        .debug_selector(|| "index-editor-view".to_string())
        .size_full()
        .flex()
        .flex_col()
        .bg(bg)
        .child(top_header)
        .child(col_headers)
        .child(body_el)
        .child(status_bar)
}
