use super::hunk_row::{render_fc_hunk_row, render_fc_info_row};
use super::layout::{FcVirtualRow, FileCompareLayout};
use super::line_rows::{render_fc_plain_row, render_fc_split_row};
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::overview_ruler::{OverviewRulerModel, render_overview_ruler};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{VirtualListScrollHandle, v_virtual_list};
use gpui_kit::{Context, InteractiveElement, IntoElement, ParentElement, Styled, div, px};
use pathfinder_core::PathFinderPalette;
use pathfinder_git::DiffScope;
use std::rc::Rc;

#[allow(clippy::too_many_arguments)]
pub(super) fn render_diff_body(
    layout: FileCompareLayout,
    path: String,
    scope: DiffScope,
    word_wrap: bool,
    total_changes: usize,
    active_change_idx: usize,
    overview_ruler: &OverviewRulerModel,
    scroll_handle: VirtualListScrollHandle,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let bg = color_to_hsla(p.editor_bg);
    let rows_rc = Rc::new(layout.rows);
    let row_sizes_rc = Rc::new(layout.row_sizes);
    let file_path_rc = Rc::new(path);

    let vlist = v_virtual_list(
        cx.entity().clone(),
        "file-compare-vlist",
        row_sizes_rc,
        move |this, range, _window, cx| {
            let show_line_numbers = this.settings.show_line_numbers;
            let p = this.palette.clone();
            let cat_v = this.catalog.clone();
            let end = range.end.min(rows_rc.len());
            let mut out = Vec::with_capacity(end.saturating_sub(range.start));
            for (idx, row) in rows_rc.iter().enumerate().take(end).skip(range.start) {
                let row_el = match row {
                    FcVirtualRow::HunkHeader {
                        h_idx,
                        header,
                        is_untracked_file,
                    } => render_fc_hunk_row(
                        idx,
                        *h_idx,
                        header,
                        *is_untracked_file,
                        &scope,
                        &p,
                        &cat_v,
                        cx,
                    ),
                    FcVirtualRow::SplitLine {
                        left,
                        right,
                        change_id,
                        row_h,
                    } => render_fc_split_row(
                        idx,
                        &file_path_rc,
                        left.as_ref(),
                        right.as_ref(),
                        *change_id == Some(active_change_idx),
                        *row_h,
                        word_wrap,
                        show_line_numbers,
                        &p,
                    ),
                    FcVirtualRow::PlainSideBySide {
                        line_no,
                        left_text,
                        right_text,
                        row_h,
                    } => render_fc_plain_row(
                        idx,
                        &file_path_rc,
                        *line_no,
                        left_text.as_deref(),
                        right_text.as_deref(),
                        *row_h,
                        word_wrap,
                        show_line_numbers,
                        &p,
                    ),
                    FcVirtualRow::InfoBanner { text, is_warning } => {
                        render_fc_info_row(idx, text, *is_warning, &p)
                    }
                };
                out.push(row_el);
            }
            out
        },
    )
    .track_scroll(&scroll_handle);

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

    div()
        .id("file-compare-body-wrap")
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
                .child(vlist)
                .vertical_scrollbar(&scroll_handle),
        )
        .child(ruler)
        .into_any_element()
}
