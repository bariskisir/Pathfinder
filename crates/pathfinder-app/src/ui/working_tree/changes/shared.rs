use super::body;
use crate::state::PathFinderApp;
use crate::ui::views::split_diff::PendingSplitScroll;
use gpui_kit::component::VirtualListScrollHandle;
use gpui_kit::{Context, IntoElement};
use pathfinder_core::{Catalog, DiffViewMode, PathFinderPalette};
use pathfinder_git::{DiffScope, FileDiff};
use std::cell::Cell;
use std::collections::HashSet;
use std::rc::Rc;

/// Reusable virtualized diff body renderer shared across Log Commit Details,
/// File History, Workflow, Stash Inspector, and Compare views.
#[allow(clippy::too_many_arguments)]
pub fn render_diff_body(
    file_diff: Option<&FileDiff>,
    scope: &DiffScope,
    mode: DiffViewMode,
    selected_lines: &HashSet<(usize, usize)>,
    p: &PathFinderPalette,
    cat: &Catalog,
    interactive_hunks: bool,
    scroll_handle: VirtualListScrollHandle,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let word_wrap = body::load_last_known_word_wrap();
    body::render_diff_body_inner(
        file_diff,
        None,
        scope,
        mode,
        word_wrap,
        true,
        selected_lines,
        p,
        cat,
        interactive_hunks,
        scroll_handle,
        None,
        None,
        None,
        "shared-diff-vlist",
        cx,
    )
}

/// Virtualized diff body renderer with block-jump scroll and active-change highlighting
/// (used by Commit Details alongside its Overview Ruler and Prev/Next Change bar).
#[allow(clippy::too_many_arguments)]
pub fn render_diff_body_with_nav(
    file_diff: Option<&FileDiff>,
    scope: &DiffScope,
    mode: DiffViewMode,
    word_wrap: bool,
    selected_lines: &HashSet<(usize, usize)>,
    p: &PathFinderPalette,
    cat: &Catalog,
    scroll_handle: VirtualListScrollHandle,
    pending_scroll: Rc<Cell<Option<PendingSplitScroll>>>,
    active_change_idx: Option<usize>,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    body::render_diff_body_inner(
        file_diff,
        None,
        scope,
        mode,
        word_wrap,
        false,
        selected_lines,
        p,
        cat,
        false,
        scroll_handle,
        Some(pending_scroll),
        active_change_idx,
        None,
        "ci-diff-vlist",
        cx,
    )
}
