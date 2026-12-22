mod filter_strip;
mod header;
mod rows;

use crate::state::{FileSortColumn, FocusedPane, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::working_tree::{PaneTabSpec, render_pane_tab_header};
use gpui_kit::component::VirtualListScrollHandle;
use gpui_kit::{Context, InteractiveElement, IntoElement, ParentElement, Styled, Window, div};
use std::rc::Rc;

/// Right Top Pane: Virtualized, Sortable `Files` Table (`Name | State | Relative Directory`)
/// with a single combined header bar holding hidden-file count, `File Filter`, `.*` regex toggle,
/// and 9 underlined icon-only filter toggles matching the desktop reference layout.
pub fn render_files_pane(
    app: &mut PathFinderApp,
    _window: &mut Window,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let p = app.palette.clone();
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();

    let bg = color_to_hsla(p.editor_bg);
    let border = color_to_hsla(p.border);

    let search = app.file_filter_input.read(cx).value().to_string();
    let ff = app.settings.file_filters.clone();
    let use_regex = app.settings.file_filter_regex;
    let match_mode = app.settings.filename_match_mode;
    let changes_scope = app.settings.changes_scope;
    let group_dirs = app.settings.changes_group_directories;
    let status_filter = app.files_status_filter;

    let (files_rc, row_sizes, total_entries, sort_col, sort_asc, files_scroll_handle, pill_counts) =
        match app.active_tab_mut() {
            Some(tab) => {
                let total = tab.status.entries.len();
                let mut modified = 0usize;
                let mut added = 0usize;
                let mut deleted = 0usize;
                let mut conflicted = 0usize;
                for entry in &tab.status.entries {
                    if entry.is_conflict {
                        conflicted += 1;
                    } else {
                        match entry.primary_change_kind() {
                            pathfinder_git::FileChangeKind::Modified
                            | pathfinder_git::FileChangeKind::TypeChanged
                            | pathfinder_git::FileChangeKind::Renamed => modified += 1,
                            pathfinder_git::FileChangeKind::Added
                            | pathfinder_git::FileChangeKind::Untracked
                            | pathfinder_git::FileChangeKind::Copied => added += 1,
                            pathfinder_git::FileChangeKind::Deleted => deleted += 1,
                            _ => {}
                        }
                    }
                }
                let (files_rc, row_sizes) = tab.get_filtered_files_scoped(
                    &ff,
                    changes_scope,
                    group_dirs,
                    status_filter,
                    &search,
                    use_regex,
                    match_mode,
                );
                (
                    files_rc,
                    row_sizes,
                    total,
                    tab.file_sort,
                    tab.file_sort_asc,
                    tab.files_scroll_handle.clone(),
                    (total, modified, added, deleted, conflicted),
                )
            }
            None => (
                Rc::new(Vec::new()),
                Rc::new(Vec::new()),
                0,
                FileSortColumn::Directory,
                true,
                VirtualListScrollHandle::new(),
                (0, 0, 0, 0, 0),
            ),
        };

    let hidden_count = total_entries.saturating_sub(files_rc.len());
    let name_w = app.column_width(crate::state::ColumnResizeTarget::FilesName);
    let state_w = app.column_width(crate::state::ColumnResizeTarget::FilesState);
    let active_drag = app.active_col_resize.map(|d| d.target);
    let right_controls =
        header::render_header_controls(app, &ff, use_regex, hidden_count, &p, &cat, cx);
    let filter_strip = filter_strip::render_status_filter_strip(app, pill_counts, &p, &cat, cx);
    let col_header = header::render_col_header(
        sort_col,
        sort_asc,
        name_w,
        state_w,
        active_drag,
        &p,
        &cat,
        cx,
    );
    let rows_body = rows::render_files_body(files_rc, row_sizes, files_scroll_handle, &p, &cat, cx);

    let focused = app.focused_pane == FocusedPane::Files;
    let header_bar = render_pane_tab_header(
        vec![PaneTabSpec {
            id: "pane-tab-files",
            label: t("pane.files"),
            active: true,
            on_select: Some(Box::new(|a, cx| {
                a.focused_pane = FocusedPane::Files;
                cx.notify();
            })),
            on_close: Some(Box::new(|a, cx| {
                a.settings.pane_visibility.files = false;
                a.persist_settings();
                cx.notify();
            })),
        }],
        focused,
        Some(right_controls),
        &p,
        cx,
    );

    div()
        .debug_selector(|| "pane-files".to_string())
        .size_full()
        .flex()
        .flex_col()
        .bg(bg)
        .border_b_1()
        .border_color(border)
        .child(header_bar)
        .child(filter_strip)
        .child(col_header)
        .child(rows_body)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn handle_file_row_click(
    this: &mut PathFinderApp,
    evt: &gpui_kit::ClickEvent,
    path: &str,
    is_conflict: bool,
    is_staged: bool,
    is_unstaged: bool,
    w: &mut Window,
    cx: &mut Context<PathFinderApp>,
) {
    this.focus_pane(FocusedPane::Files, w, cx);
    let mods = evt.modifiers();
    let (shift, ctrl) = (mods.shift, mods.control || mods.platform);
    if shift {
        this.select_file_range(path.to_string(), ctrl, cx);
    } else {
        this.select_file(path.to_string(), ctrl, cx);
    }
    if evt.click_count() >= 2 && !shift && !ctrl {
        if is_conflict {
            this.open_conflict_solver(Some(path.to_string()), cx);
        } else if this.settings.double_click_stages {
            if is_staged && !is_unstaged {
                this.unstage_selected_files(cx);
            } else {
                this.stage_selected_files(cx);
            }
        } else {
            this.open_file_compare(Some(path.to_string()), cx);
        }
    }
}
