use super::row::{IE_ROW_HEIGHT, render_index_editor_row};
use super::{IE_GUTTER_WIDTH, IndexEditorViewData};
use crate::foundation::{Catalog, PathFinderPalette};
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::overview_ruler::{OVERVIEW_RULER_WIDTH, render_overview_ruler};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::v_virtual_list;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, MouseButton, MouseDownEvent, ParentElement, ScrollEvent,
    ScrollStrategy, StatefulInteractiveElement, Styled, Window, div, px, relative, rems, size,
};
use std::rc::Rc;

pub(super) fn render_index_editor_body(
    app: &mut PathFinderApp,
    data: &IndexEditorViewData,
    active_change_idx: usize,
    p: &PathFinderPalette,
    window: &mut Window,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let bg = color_to_hsla(p.editor_bg);
    let border = color_to_hsla(p.border);
    let total_changes = data.doc.changes.len();
    let scroll_handle = app.index_editor_scroll_handle.clone();
    if let Some(target_row) = app.pending_index_editor_scroll {
        if f32::from(scroll_handle.base_handle().bounds().size.height) > 1.0 {
            app.pending_index_editor_scroll = None;
            scroll_handle.scroll_to_item(target_row, ScrollStrategy::Center);
        } else {
            let weak = cx.entity().downgrade();
            window.defer(cx, move |_, cx| {
                let _ = weak.update(cx, |_, cx| cx.notify());
            });
        }
    }
    let rows_rc = Rc::new(data.doc.rows.clone());
    let row_sizes_rc = Rc::new(vec![size(px(0.0), px(IE_ROW_HEIGHT)); rows_rc.len()]);
    let file_path_rc = Rc::new(data.path.clone());
    let focus_line_1based = if let Some(edit_idx) = app.index_editor_editing_line {
        edit_idx + 1
    } else {
        data.doc.changes.get(active_change_idx).map_or(1, |c| c.index_line_1based)
    };
    let approx_pane_w =
        ((app.last_viewport_width - OVERVIEW_RULER_WIDTH - 12.0 - IE_GUTTER_WIDTH * 2.0) / 3.0).max(180.0);
    let max_scroll_x = ((data.doc.max_line_chars as f32 * 7.4 + 48.0) - approx_pane_w).max(0.0);
    if app.index_editor_scroll_x > max_scroll_x {
        app.index_editor_scroll_x = max_scroll_x;
    }
    let scroll_x = app.index_editor_scroll_x;

    let vlist =
        v_virtual_list(cx.entity(), "index-editor-vlist", row_sizes_rc, move |this, range, _window, cx| {
            let show_line_numbers = this.settings.show_line_numbers;
            let p_row = this.palette.clone();
            let editing_line = this.index_editor_editing_line;
            let line_input = this.index_editor_line_input.clone();
            let sx = this.index_editor_scroll_x;
            let end = range.end.min(rows_rc.len());
            let mut out = Vec::with_capacity(end.saturating_sub(range.start));
            for (idx, row) in rows_rc.iter().enumerate().take(end).skip(range.start) {
                out.push(render_index_editor_row(
                    idx,
                    &file_path_rc,
                    row,
                    active_change_idx,
                    focus_line_1based,
                    sx,
                    show_line_numbers,
                    editing_line,
                    &line_input,
                    &p_row,
                    cx,
                ));
            }
            out
        })
        .track_scroll(&scroll_handle);

    let hscroll_row = div()
        .h(px(12.0))
        .w_full()
        .pr(px(12.0))
        .flex_shrink_0()
        .flex()
        .items_center()
        .child(render_hscroll_track("ie-hscroll-left", scroll_x, max_scroll_x, p, cx))
        .child(
            div()
                .w(px(IE_GUTTER_WIDTH))
                .h_full()
                .flex_shrink_0()
                .bg(color_to_hsla(p.panel_bg))
                .border_t_1()
                .border_x_1()
                .border_color(border),
        )
        .child(render_hscroll_track("ie-hscroll-mid", scroll_x, max_scroll_x, p, cx))
        .child(
            div()
                .w(px(IE_GUTTER_WIDTH))
                .h_full()
                .flex_shrink_0()
                .bg(color_to_hsla(p.panel_bg))
                .border_t_1()
                .border_x_1()
                .border_color(border),
        )
        .child(render_hscroll_track("ie-hscroll-right", scroll_x, max_scroll_x, p, cx));

    let ruler = render_overview_ruler(
        "index-editor-overview-ruler",
        "ie-ruler-marker",
        &data.overview_ruler,
        (total_changes > 0).then_some(active_change_idx),
        p,
        |this, target_row, change_idx, cx| {
            this.jump_to_index_editor_marker(target_row, change_idx, cx);
        },
        cx,
    );

    div()
        .id("index-editor-body-wrap")
        .flex_1()
        .min_h(px(0.0))
        .w_full()
        .overflow_hidden()
        .flex()
        .bg(bg)
        .child(
            div()
                .id("ie-index-editor")
                .debug_selector(|| "ie-index-editor".to_string())
                .flex_1()
                .min_w(px(0.0))
                .h_full()
                .overflow_hidden()
                .flex()
                .flex_col()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, w, cx| {
                        if this.index_editor_editing_line.take().is_some() {
                            cx.notify();
                        }
                        this.focus_special_view_root(w, cx);
                    }),
                )
                .on_scroll(cx.listener(move |this, evt: &ScrollEvent, _, cx| {
                    let delta = evt.delta.pixel_delta(px(20.0));
                    let dx = f32::from(delta.x);
                    let horiz = if dx.abs() > 0.5 {
                        -dx
                    } else if evt.modifiers.shift {
                        -f32::from(delta.y)
                    } else {
                        0.0
                    };
                    if horiz.abs() > 0.5 {
                        this.index_editor_scroll_x = (this.index_editor_scroll_x + horiz).clamp(0.0, max_scroll_x);
                        cx.notify();
                    }
                }))
                .child(
                    div()
                        .id("index-editor-scroll-area")
                        .relative()
                        .flex_1()
                        .min_h(px(0.0))
                        .min_w(px(0.0))
                        .w_full()
                        .overflow_hidden()
                        .child(vlist)
                        .vertical_scrollbar(&scroll_handle),
                )
                .child(hscroll_row),
        )
        .child(ruler)
}

pub(super) fn render_status_bar(
    path: &str,
    line: usize,
    col: usize,
    p: &PathFinderPalette,
    cat: &Catalog,
) -> impl IntoElement + use<> {
    let border = color_to_hsla(p.border);
    let panel_bg = color_to_hsla(p.panel_bg);
    let muted = color_to_hsla(p.muted_fg);

    div()
        .id("ie-status-bar")
        .debug_selector(|| "ie-status-bar".to_string())
        .h(px(22.0))
        .w_full()
        .flex_shrink_0()
        .px(px(8.0))
        .bg(panel_bg)
        .border_t_1()
        .border_color(border)
        .flex()
        .items_center()
        .justify_between()
        .text_size(rems(0.6875))
        .text_color(muted)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.0))
                .child(cat.t("status.ready").to_string())
                .child(div().w(px(1.0)).h(px(12.0)).bg(border))
                .child(path.to_string()),
        )
        .child(format!("{line}:{col}"))
}

#[path = "horizontal_scroll.rs"]
mod horizontal_scroll;
use horizontal_scroll::render_hscroll_track;
