mod actions;
mod binary;
mod body;
mod controls;
mod header;
mod hunk_row;
mod line_rows;
mod rows;
mod split_body;
mod syntax;

pub(crate) use hunk_row::{render_hunk_header_row, render_truncated_row};
pub(crate) use syntax::syntax_token_color;

use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::truncate_header_path;
use gpui_kit::component::VirtualListScrollHandle;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, Styled, Window, div,
    prelude::FluentBuilder as _,
};
use pathfinder_core::{Catalog, DiffViewMode, PathFinderPalette, Perspective};
use pathfinder_git::{DiffScope, FileDiff};
use std::collections::HashSet;
use std::rc::Rc;

/// Reusable virtualized diff body renderer shared across Log Commit Details,
/// Commit Inspector, File History, Workflow, and Compare views.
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
        "shared-diff-vlist",
        cx,
    )
}

/// Center Bottom Pane: Virtualized Unified & Zero-Gap Split Diff Viewer with Compact/Full File
/// context, Word Wrap, Hunk & Block Stage/Unstage/Discard, syntax highlighting, EOL badge,
/// and inline image preview.
pub fn render_changes_pane(
    app: &mut PathFinderApp,
    _window: &mut Window,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let p = app.palette.clone();
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let bg = color_to_hsla(p.editor_bg);

    let (
        scope,
        diffs,
        selected_lines,
        file_eol,
        repo_root,
        diff_scroll_handle,
        pending_diff_scroll,
    ) = match app.active_tab() {
        Some(tab) => (
            tab.diff_scope.clone(),
            tab.current_diffs.clone(),
            tab.selected_diff_lines.clone(),
            tab.current_file_eol,
            Some(tab.repo.root().to_path_buf()),
            tab.diff_scroll_handle.clone(),
            Some(tab.pending_diff_scroll.clone()),
        ),
        None => (
            DiffScope::WorkingTreeVsIndex,
            Rc::new(Vec::new()),
            HashSet::new(),
            None,
            None,
            VirtualListScrollHandle::new(),
            None,
        ),
    };

    let diff_mode = app.settings.diff_mode;
    let diff_compact = app.settings.diff_compact;
    let word_wrap = app.settings.diff_word_wrap;
    body::store_last_known_word_wrap(word_wrap);
    let ignore_ws = app.settings.ignore_whitespace;
    let ctx_lines = app.settings.diff_context_lines;

    let ctrl_slot = controls::render_changes_controls(
        &scope,
        false,
        diff_mode,
        diff_compact,
        word_wrap,
        ignore_ws,
        ctx_lines,
        file_eol,
        &p,
        &cat,
        cx,
    );

    let header_title = if let Some(fd) = diffs.first() {
        let max_path_chars = if app.perspective == Perspective::Review {
            64
        } else {
            20
        };
        let short_path = truncate_header_path(fd.display_path(), max_path_chars);
        format!(
            "{} — {short_path} (+{} -{})",
            t("pane.changes"),
            fd.additions,
            fd.deletions
        )
    } else {
        t("pane.changes")
    };

    let diff_body = body::render_diff_body_inner(
        diffs.first(),
        repo_root.as_deref(),
        &scope,
        diff_mode,
        word_wrap,
        false,
        &selected_lines,
        &p,
        &cat,
        true,
        diff_scroll_handle,
        pending_diff_scroll,
        "changes-diff-vlist",
        cx,
    );

    let conflict_file_path = app.active_tab().and_then(|tab| {
        let sel = tab.selected_files.first()?;
        tab.status
            .entries
            .iter()
            .any(|e| &e.path == sel && e.is_conflict)
            .then(|| sel.clone())
    });

    let conflict_strip =
        conflict_file_path.map(|cpath| actions::render_conflict_file_strip(cpath, &p, &cat, cx));
    let header_bar = header::render_changes_header_bar(
        header_title,
        app.hovered_gutter_block.as_ref(),
        ctrl_slot,
        &p,
        &cat,
    );

    div()
        .debug_selector(|| "pane-changes".to_string())
        .size_full()
        .flex()
        .flex_col()
        .bg(bg)
        .child(header_bar)
        .when_some(conflict_strip, |el, strip| el.child(strip))
        .child(diff_body)
}
