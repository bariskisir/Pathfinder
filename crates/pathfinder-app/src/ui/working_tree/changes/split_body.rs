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
    let ruler = render_diff_mini_ruler(fd, p);
    let viewport = div()
        .id(SharedString::from(format!("{vlist_id}-wrap")))
        .debug_selector(move || format!("{vlist_id}-wrap"))
        .relative()
        .flex_1()
        .min_w(gpui_kit::px(0.0))
        .min_h(gpui_kit::px(0.0))
        .h_full()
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
        .horizontal_scrollbar(&scroll_handle);

    div()
        .flex_1()
        .min_h(gpui_kit::px(0.0))
        .size_full()
        .flex()
        .flex_row()
        .overflow_hidden()
        .child(viewport)
        .child(ruler)
        .into_any_element()
}

/// Renders a slim right-edge hunk overview strip highlighting additions, deletions, and edits.
fn render_diff_mini_ruler(fd: &FileDiff, p: &PathFinderPalette) -> impl IntoElement + use<> {
    use pathfinder_git::DiffLineKind;
    let total: usize = fd.hunks.iter().map(|h| h.lines.len().max(1)).sum();
    let total_f = (total.max(1)) as f32;
    let bg = color_to_hsla(p.panel_bg);
    let border = color_to_hsla(p.border);
    let add_c = color_to_hsla(p.gutter_added);
    let del_c = color_to_hsla(p.gutter_deleted);
    let mod_c = color_to_hsla(p.git_modified);

    let mut strip = div()
        .w(gpui_kit::px(7.0))
        .h_full()
        .flex_shrink_0()
        .bg(bg)
        .border_l_1()
        .border_color(border)
        .relative()
        .overflow_hidden();

    let mut line_cursor = 0usize;
    for hunk in &fd.hunks {
        let mut i = 0;
        while i < hunk.lines.len() {
            let k = hunk.lines[i].kind;
            if matches!(k, DiffLineKind::Addition | DiffLineKind::Deletion) {
                let start = line_cursor + i;
                let (mut has_add, mut has_del) = (false, false);
                while i < hunk.lines.len()
                    && matches!(
                        hunk.lines[i].kind,
                        DiffLineKind::Addition | DiffLineKind::Deletion
                    )
                {
                    if hunk.lines[i].kind == DiffLineKind::Addition {
                        has_add = true;
                    } else {
                        has_del = true;
                    }
                    i += 1;
                }
                let span = (line_cursor + i).saturating_sub(start).max(1);
                let top_frac = (start as f32 / total_f).clamp(0.0, 0.98);
                let h_frac = (span as f32 / total_f).clamp(0.015, 1.0 - top_frac);
                let color = match (has_add, has_del) {
                    (true, true) => mod_c,
                    (true, false) => add_c,
                    _ => del_c,
                };
                strip = strip.child(
                    div()
                        .absolute()
                        .left(gpui_kit::px(1.0))
                        .right(gpui_kit::px(1.0))
                        .top(gpui_kit::relative(top_frac))
                        .h(gpui_kit::relative(h_frac))
                        .min_h(gpui_kit::px(3.0))
                        .rounded(gpui_kit::px(1.0))
                        .bg(color),
                );
            } else {
                i += 1;
            }
        }
        line_cursor += hunk.lines.len().max(1);
    }
    strip
}
