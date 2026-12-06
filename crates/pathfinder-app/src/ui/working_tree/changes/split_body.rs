use crate::state::{FocusedPane, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::split_diff::{
    PendingSplitScroll, SplitDiffConfig, render_zero_gap_split_diff,
};
use gpui_kit::component::VirtualListScrollHandle;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, MouseButton, ParentElement, SharedString, Styled,
    div, prelude::FluentBuilder as _,
};
use pathfinder_core::{Catalog, PathFinderPalette};
use pathfinder_git::{DiffScope, FileDiff};
use std::cell::Cell;
use std::collections::HashSet;
use std::rc::Rc;

#[allow(clippy::too_many_arguments)]
pub(super) fn render_split_diff_panel(
    fd: &FileDiff,
    file_path: String,
    scope: &DiffScope,
    word_wrap: bool,
    sync_wrap_from_settings: bool,
    selected_lines: &HashSet<(usize, usize)>,
    interactive_hunks: bool,
    is_wt: bool,
    is_staged: bool,
    is_changes_pane: bool,
    scroll_handle: VirtualListScrollHandle,
    pending_scroll: Option<Rc<Cell<Option<PendingSplitScroll>>>>,
    active_change_idx: Option<usize>,
    vlist_id: &'static str,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let bg = color_to_hsla(p.editor_bg);
    let truncated_notice = fd.truncated.then(|| {
        let shown = fd
            .hunks
            .iter()
            .map(|h| h.lines.len())
            .sum::<usize>()
            .to_string();
        let total = fd.total_lines.to_string();
        cat.tf(
            "changes.truncated_notice",
            &[("shown", &shown), ("total", &total)],
        )
    });
    let split_view = render_zero_gap_split_diff(
        vlist_id,
        fd,
        selected_lines,
        truncated_notice,
        SplitDiffConfig {
            prefix: "ch",
            file_path,
            scope: scope.clone(),
            interactive: interactive_hunks,
            is_wt,
            is_staged,
            is_file_compare: false,
            can_edit_right: false,
            editing_right_line: None,
            word_wrap,
            sync_wrap_from_settings,
            active_change_idx,
            line_no_w: 38.0,
        },
        scroll_handle.clone(),
        pending_scroll,
        cx,
    );
    div()
        .id(SharedString::from(format!("{vlist_id}-wrap")))
        .relative()
        .flex_1()
        .w_full()
        .overflow_hidden()
        .bg(bg)
        .when(is_changes_pane, |el| {
            el.on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    this.focus_pane(FocusedPane::Changes, window, cx);
                    cx.notify();
                }),
            )
        })
        .child(split_view)
        .vertical_scrollbar(&scroll_handle)
        .horizontal_scrollbar(&scroll_handle)
        .into_any_element()
}
