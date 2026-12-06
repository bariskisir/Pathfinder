mod header;
mod rows;

use crate::state::{FileSortColumn, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::working_tree::pane_header_with_slot;
use gpui_kit::component::VirtualListScrollHandle;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    Window, div, px,
};
use std::rc::Rc;

/// Center Top Pane: Virtualized, Sortable Files Table with filter toggles.
pub fn render_files_pane(
    app: &mut PathFinderApp,
    _window: &mut Window,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let p = app.palette.clone();
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();

    let bg = color_to_hsla(p.editor_bg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);

    let search = app.file_filter_input.read(cx).value().to_string();
    let ff = app.settings.file_filters.clone();

    let (files_rc, row_sizes, sort_col, sort_asc, files_scroll_handle) = match app.active_tab_mut()
    {
        Some(tab) => {
            let (files_rc, row_sizes) = tab.get_filtered_files(&ff, &search);
            (
                files_rc,
                row_sizes,
                tab.file_sort,
                tab.file_sort_asc,
                tab.files_scroll_handle.clone(),
            )
        }
        None => (
            Rc::new(Vec::new()),
            Rc::new(Vec::new()),
            FileSortColumn::Directory,
            true,
            VirtualListScrollHandle::new(),
        ),
    };

    let file_count = files_rc.len();
    let filter_bar = header::render_filter_bar(app, &ff, &p, &cat, cx);
    let col_header = header::render_col_header(sort_col, sort_asc, &p, &cat, cx);
    let rows_body = rows::render_files_body(files_rc, row_sizes, files_scroll_handle, &p, &cat, cx);

    let hdr_actions = div()
        .flex()
        .items_center()
        .gap(px(6.0))
        .child(
            div()
                .id("files-stage-all")
                .cursor_pointer()
                .text_color(color_to_hsla(p.git_added))
                .on_click(cx.listener(|this, _, _, cx| this.stage_all(cx)))
                .child(t("files.stage_all")),
        )
        .child(
            div()
                .id("files-unstage-all")
                .cursor_pointer()
                .text_color(muted)
                .on_click(cx.listener(|this, _, _, cx| this.unstage_all(cx)))
                .child(t("files.unstage_all")),
        )
        .into_any_element();

    div()
        .debug_selector(|| "pane-files".to_string())
        .size_full()
        .flex()
        .flex_col()
        .bg(bg)
        .border_b_1()
        .border_color(border)
        .child(pane_header_with_slot(
            format!("{} ({})", t("pane.files"), file_count),
            &p,
            Some(hdr_actions),
        ))
        .child(filter_bar)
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
    this.focus_pane(crate::state::FocusedPane::Files, w, cx);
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
