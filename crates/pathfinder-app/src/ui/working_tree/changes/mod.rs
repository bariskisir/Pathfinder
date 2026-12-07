mod actions;
mod binary;
mod body;
mod controls;
mod header;
mod hunk_row;
mod line_rows;
mod menu;
mod rows;
mod shared;
mod split_body;
mod syntax;

pub(crate) use controls::underlined_toggle;
pub(crate) use hunk_row::{render_hunk_header_row, render_truncated_row};
pub use shared::{render_diff_body, render_diff_body_with_nav};
pub(crate) use syntax::syntax_token_color;

use crate::state::{FocusedPane, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::truncate_header_path;
use gpui_kit::component::VirtualListScrollHandle;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, MouseButton, ParentElement, Styled, Window, div,
    prelude::FluentBuilder as _,
};
use pathfinder_core::Perspective;
use pathfinder_git::DiffScope;
use std::collections::HashSet;
use std::rc::Rc;

/// Center Lower Pane: Virtualized Unified & Zero-Gap Split Diff Viewer with
/// underlined controls, narrow left scope rail (`WT / IDX / HEAD ◀`), Compact/Full File context,
/// Word Wrap, Hunk & Block Stage/Unstage/Discard, syntax highlighting, EOL badge, and inline image preview.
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

    let diff_stats = diffs.first().map(count_change_stats);
    let has_diff_lines = diffs.first().is_some_and(|d| !d.hunks.is_empty());
    let ctrl_slot = controls::render_changes_controls(
        app,
        &scope,
        has_diff_lines,
        diff_stats,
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

    let scope_label = match scope {
        DiffScope::WorkingTreeVsIndex => cat.t("changes.wt_index").to_string(),
        DiffScope::IndexVsHead => cat.t("changes.index_head").to_string(),
        DiffScope::WorkingTreeVsHead => cat.t("changes.wt_head").to_string(),
        DiffScope::Commit(_) | DiffScope::Range { .. } => String::new(),
    };

    let selected_state_lbl = app.active_tab().and_then(|tab| {
        let sel = tab.selected_files.first()?;
        tab.status
            .entries
            .iter()
            .find(|e| &e.path == sel)
            .map(|e| crate::ui::format::format_file_state_label(e, &cat))
    });

    let header_title = if let Some(fd) = diffs.first() {
        let max_path_chars = if app.perspective == Perspective::Review {
            52
        } else {
            28
        };
        let short_path = truncate_header_path(fd.display_path(), max_path_chars);
        let state_lbl = selected_state_lbl.unwrap_or_else(|| {
            if fd.is_new_file {
                "Added".to_string()
            } else if fd.is_deleted_file {
                "Deleted".to_string()
            } else if fd.is_renamed {
                "Renamed".to_string()
            } else {
                "Modified".to_string()
            }
        });
        let base = cat.tf(
            "changes.of_file",
            &[("file", &short_path), ("state", &state_lbl)],
        );
        let mut title = if scope_label.is_empty() {
            base
        } else {
            format!("{base} — {scope_label}")
        };
        if let Some(eol) = file_eol {
            title.push_str(&format!(" (EOL: {eol})"));
        }
        title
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
        None,
        app.changes_syntax_override.as_deref(),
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
    let inline_strip = menu::render_changes_inline_strip(app, &p, &cat, cx);
    let focused = app.focused_pane == FocusedPane::Changes;
    let header_bar = header::render_changes_header_bar(
        header_title,
        focused,
        app.hovered_gutter_block.as_ref(),
        ctrl_slot,
        &p,
        &cat,
        cx,
    );
    let scope_rail = controls::render_scope_rail(&scope, false, &p, &cat, cx);

    div()
        .debug_selector(|| "pane-changes".to_string())
        .size_full()
        .flex()
        .flex_col()
        .bg(bg)
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, w, cx| this.focus_pane(FocusedPane::Changes, w, cx)),
        )
        .child(header_bar)
        .when_some(inline_strip, gpui_kit::ParentElement::child)
        .when_some(conflict_strip, gpui_kit::ParentElement::child)
        .child(
            div()
                .flex_1()
                .min_h(gpui_kit::px(0.0))
                .w_full()
                .flex()
                .flex_row()
                .overflow_hidden()
                .child(scope_rail)
                .child(
                    div()
                        .flex_1()
                        .min_w(gpui_kit::px(0.0))
                        .h_full()
                        .flex()
                        .flex_col()
                        .overflow_hidden()
                        .child(diff_body),
                ),
        )
}

/// Computes `(pure_additions, pure_deletions, modified_lines)` across all hunks of a diff.
fn count_change_stats(fd: &pathfinder_git::FileDiff) -> (usize, usize, usize) {
    use pathfinder_git::DiffLineKind;
    let (mut added, mut deleted, mut modified) = (0usize, 0usize, 0usize);
    for h in &fd.hunks {
        let mut i = 0;
        while i < h.lines.len() {
            if matches!(
                h.lines[i].kind,
                DiffLineKind::Deletion | DiffLineKind::Addition
            ) {
                let (mut d, mut a) = (0usize, 0usize);
                while i < h.lines.len()
                    && matches!(
                        h.lines[i].kind,
                        DiffLineKind::Deletion | DiffLineKind::Addition
                    )
                {
                    if h.lines[i].kind == DiffLineKind::Deletion {
                        d += 1;
                    } else {
                        a += 1;
                    }
                    i += 1;
                }
                let paired = d.min(a);
                modified += paired;
                added += a - paired;
                deleted += d - paired;
            } else {
                i += 1;
            }
        }
    }
    (added, deleted, modified)
}
