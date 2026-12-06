use super::hunk_row::render_fc_info_row;
use super::layout::{FcPlainRow, PlainCompareLayout};
use super::plain_row::render_fc_plain_row;
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::overview_ruler::{OverviewRulerModel, render_overview_ruler};
use crate::ui::views::split_diff::{
    PendingSplitScroll, SplitDiffConfig, render_zero_gap_split_diff,
};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{VirtualListScrollHandle, v_virtual_list};
use gpui_kit::{
    Context, InteractiveElement, IntoElement, MouseButton, ParentElement, Styled, div, px,
};
use pathfinder_core::PathFinderPalette;
use pathfinder_git::{DiffScope, FileDiff};
use std::cell::Cell;
use std::collections::HashSet;
use std::rc::Rc;

#[allow(clippy::too_many_arguments)]
pub(super) fn render_diff_body(
    file_diff: Option<&FileDiff>,
    plain_layout: Option<PlainCompareLayout>,
    truncated_notice: Option<String>,
    path: String,
    scope: DiffScope,
    can_edit_right: bool,
    editing_right: bool,
    editing_right_line: Option<usize>,
    word_wrap: bool,
    total_changes: usize,
    active_change_idx: usize,
    overview_ruler: &OverviewRulerModel,
    scroll_handle: VirtualListScrollHandle,
    pending_scroll: Rc<Cell<Option<PendingSplitScroll>>>,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let bg = color_to_hsla(p.editor_bg);
    let is_wt = scope == DiffScope::WorkingTreeVsIndex;
    let is_staged = scope == DiffScope::IndexVsHead;

    let scroll_content: gpui_kit::AnyElement =
        if let Some(fd) = file_diff.filter(|d| !d.hunks.is_empty()) {
            let empty_sel = HashSet::new();
            render_zero_gap_split_diff(
                "file-compare-vlist",
                fd,
                &empty_sel,
                truncated_notice,
                SplitDiffConfig {
                    prefix: "fc",
                    file_path: path,
                    scope,
                    interactive: is_wt || is_staged,
                    is_wt,
                    is_staged,
                    is_file_compare: true,
                    can_edit_right,
                    editing_right_line,
                    word_wrap,
                    sync_wrap_from_settings: false,
                    active_change_idx: (total_changes > 0).then_some(active_change_idx),
                    line_no_w: 44.0,
                },
                scroll_handle.clone(),
                Some(pending_scroll),
                cx,
            )
            .into_any_element()
        } else {
            let layout = plain_layout.unwrap_or_default();
            let rows_rc = Rc::new(layout.rows);
            let row_sizes_rc = Rc::new(layout.row_sizes);
            let file_path_rc = Rc::new(path);
            v_virtual_list(
                cx.entity().clone(),
                "file-compare-vlist",
                row_sizes_rc,
                move |this, range, _window, cx| {
                    let show_line_numbers = this.settings.show_line_numbers;
                    let p = this.palette.clone();
                    let line_input = this.file_compare_line_input.clone();
                    let end = range.end.min(rows_rc.len());
                    let mut out = Vec::with_capacity(end.saturating_sub(range.start));
                    for (idx, row) in rows_rc.iter().enumerate().take(end).skip(range.start) {
                        let el = match row {
                            FcPlainRow::PlainSideBySide {
                                line_no,
                                left_text,
                                right_text,
                                row_h,
                            } => {
                                let is_ed = editing_right_line
                                    .is_some_and(|ed| (*line_no as usize) == ed + 1);
                                render_fc_plain_row(
                                    idx,
                                    &file_path_rc,
                                    *line_no,
                                    left_text.as_deref(),
                                    right_text.as_deref(),
                                    can_edit_right,
                                    is_ed.then_some(&line_input),
                                    *row_h,
                                    word_wrap,
                                    show_line_numbers,
                                    &p,
                                    cx,
                                )
                            }
                            FcPlainRow::InfoBanner { text, is_warning } => {
                                render_fc_info_row(idx, text, *is_warning, &p)
                            }
                        };
                        out.push(el);
                    }
                    out
                },
            )
            .track_scroll(&scroll_handle)
            .into_any_element()
        };

    let ruler = render_overview_ruler(
        "file-compare-overview-ruler",
        "fc-ruler-marker",
        overview_ruler,
        (total_changes > 0).then_some(active_change_idx),
        p,
        |this, target_row, change_idx, cx| {
            this.jump_to_file_compare_marker(target_row, change_idx, cx);
        },
        cx,
    );

    let body_sel = if editing_right {
        "file-compare-edit-body"
    } else {
        "file-compare-body-wrap"
    };

    div()
        .id("file-compare-body-wrap")
        .debug_selector(move || body_sel.to_string())
        .flex_1()
        .w_full()
        .overflow_hidden()
        .flex()
        .bg(bg)
        .child(
            div()
                .id("file-compare-scroll-area")
                .relative()
                .flex_1()
                .min_w(px(0.0))
                .h_full()
                .overflow_hidden()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, w, cx| {
                        if this.file_compare_editing_line.take().is_some() {
                            cx.notify();
                        }
                        this.focus_special_view_root(w, cx);
                    }),
                )
                .child(scroll_content)
                .vertical_scrollbar(&scroll_handle)
                .horizontal_scrollbar(&scroll_handle),
        )
        .child(ruler)
        .into_any_element()
}
