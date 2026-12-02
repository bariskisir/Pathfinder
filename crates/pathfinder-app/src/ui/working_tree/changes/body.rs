use super::binary::render_binary_preview;
use super::hunk_row::{render_hunk_header_row, render_truncated_row};
use super::line_rows::{render_split_line_row, render_unified_line_row};
use super::rows::{DiffVirtualRow, build_diff_rows};
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{VirtualListScrollHandle, v_virtual_list};
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString, Styled, div, px,
};
use pathfinder_core::{Catalog, DiffViewMode, PathFinderPalette};
use pathfinder_git::{DiffScope, FileDiff};
use std::collections::HashSet;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};

static LAST_KNOWN_WORD_WRAP: AtomicBool = AtomicBool::new(true);

pub(super) fn store_last_known_word_wrap(word_wrap: bool) {
    LAST_KNOWN_WORD_WRAP.store(word_wrap, Ordering::Relaxed);
}

pub(super) fn load_last_known_word_wrap() -> bool {
    LAST_KNOWN_WORD_WRAP.load(Ordering::Relaxed)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_diff_body_inner(
    file_diff: Option<&FileDiff>,
    repo_root: Option<&std::path::Path>,
    scope: &DiffScope,
    mode: DiffViewMode,
    word_wrap: bool,
    sync_wrap_from_settings: bool,
    selected_lines: &HashSet<(usize, usize)>,
    p: &PathFinderPalette,
    cat: &Catalog,
    interactive_hunks: bool,
    scroll_handle: VirtualListScrollHandle,
    vlist_id: &'static str,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let bg = color_to_hsla(p.editor_bg);
    let muted = color_to_hsla(p.muted_fg);

    let Some(fd) = file_diff else {
        return div()
            .flex_1()
            .w_full()
            .bg(bg)
            .font_family("Consolas")
            .text_xs()
            .p(px(16.0))
            .text_color(muted)
            .child(cat.t("changes.no_diff").to_string())
            .into_any_element();
    };

    if fd.is_binary {
        return render_binary_preview(fd, repo_root, p, cat);
    }

    let is_wt = *scope == DiffScope::WorkingTreeVsIndex;
    let is_staged = *scope == DiffScope::IndexVsHead;
    let file_path = fd.display_path().to_string();
    let (rows, row_sizes) = build_diff_rows(
        fd,
        mode,
        word_wrap,
        is_wt,
        interactive_hunks,
        selected_lines,
        cat,
    );

    let rows_rc = Rc::new(rows);
    let row_sizes_rc = Rc::new(row_sizes);
    let file_path_rc = Rc::new(file_path);

    let vlist = v_virtual_list(
        cx.entity().clone(),
        vlist_id,
        row_sizes_rc,
        move |this, range, _window, cx| {
            let show_line_numbers = this.settings.show_line_numbers;
            let live_wrap = if sync_wrap_from_settings {
                let setting_wrap = this.settings.diff_word_wrap;
                if setting_wrap != word_wrap {
                    LAST_KNOWN_WORD_WRAP.store(setting_wrap, Ordering::Relaxed);
                    cx.notify();
                }
                setting_wrap
            } else {
                word_wrap
            };
            let p = this.palette.clone();
            let cat_v = this.catalog.clone();
            let end = range.end.min(rows_rc.len());
            let mut out = Vec::with_capacity(end.saturating_sub(range.start));

            for (idx, row) in rows_rc.iter().enumerate().take(end).skip(range.start) {
                let el = match row {
                    DiffVirtualRow::HunkHeader {
                        h_idx,
                        header,
                        sel_count_in_hunk,
                        is_untracked_file,
                        untracked_path,
                    } => render_hunk_header_row(
                        idx,
                        *h_idx,
                        header,
                        *sel_count_in_hunk,
                        *is_untracked_file,
                        untracked_path,
                        interactive_hunks,
                        is_wt,
                        is_staged,
                        &p,
                        &cat_v,
                        cx,
                    ),
                    DiffVirtualRow::UnifiedLine {
                        h_idx,
                        l_idx,
                        line,
                        selectable,
                        is_selected,
                        row_h,
                    } => render_unified_line_row(
                        *h_idx,
                        *l_idx,
                        line,
                        *selectable,
                        *is_selected,
                        *row_h,
                        &file_path_rc,
                        live_wrap,
                        show_line_numbers,
                        &p,
                        cx,
                    ),
                    DiffVirtualRow::SplitLine { left, right, row_h } => render_split_line_row(
                        idx,
                        &file_path_rc,
                        left.as_ref(),
                        right.as_ref(),
                        *row_h,
                        live_wrap,
                        show_line_numbers,
                        &p,
                    ),
                    DiffVirtualRow::TruncatedNotice { text } => render_truncated_row(idx, text, &p),
                };
                out.push(el);
            }
            out
        },
    )
    .track_scroll(&scroll_handle);

    div()
        .id(SharedString::from(format!("{vlist_id}-wrap")))
        .relative()
        .flex_1()
        .w_full()
        .overflow_hidden()
        .bg(bg)
        .child(vlist)
        .vertical_scrollbar(&scroll_handle)
        .into_any_element()
}
