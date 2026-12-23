use super::*;

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_col_header(
    sort_col: FileSortColumn,
    sort_asc: bool,
    name_w: f32,
    state_w: f32,
    active_drag: Option<ColumnResizeTarget>,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let t = |k: &str| cat.t(k).to_string();
    let muted = color_to_hsla(p.muted_fg);
    let fg = color_to_hsla(p.editor_fg);
    let border = color_to_hsla(p.border);

    let sort_arrow = |col: FileSortColumn| -> &'static str {
        if sort_col == col { if sort_asc { " ▲" } else { " ▼" } } else { "" }
    };

    div()
        .h(px(22.0))
        .w_full()
        .pl(px(8.0))
        .pr(px(14.0))
        .flex()
        .items_center()
        .gap(px(4.0))
        .bg(color_to_hsla(p.sidebar_bg))
        .border_b_1()
        .border_color(border)
        .text_xs()
        .text_color(muted)
        .child(
            div()
                .w(px(18.0))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .text_size(rems(0.625))
                .child("✓"),
        )
        .child(
            div()
                .id("sort-name")
                .w(px(name_w))
                .flex_shrink_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .cursor_pointer()
                .text_color(if sort_col == FileSortColumn::Name { fg } else { muted })
                .on_click(cx.listener(|this, _, _, cx| {
                    this.toggle_file_sort(FileSortColumn::Name, cx);
                }))
                .child(format!("{}{}", t("files.col_name"), sort_arrow(FileSortColumn::Name))),
        )
        .child(col_resize_handle(
            "col-resize-files-name",
            ColumnResizeTarget::FilesName,
            active_drag == Some(ColumnResizeTarget::FilesName),
            p,
            cx,
        ))
        .child(
            div()
                .id("sort-st")
                .w(px(state_w))
                .flex_shrink_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .cursor_pointer()
                .text_color(if sort_col == FileSortColumn::State { fg } else { muted })
                .on_click(cx.listener(|this, _, _, cx| {
                    this.toggle_file_sort(FileSortColumn::State, cx);
                }))
                .child(format!("{}{}", t("files.col_state"), sort_arrow(FileSortColumn::State))),
        )
        .child(col_resize_handle(
            "col-resize-files-state",
            ColumnResizeTarget::FilesState,
            active_drag == Some(ColumnResizeTarget::FilesState),
            p,
            cx,
        ))
        .child(
            div()
                .id("sort-dir")
                .flex_1()
                .min_w(px(0.0))
                .overflow_hidden()
                .whitespace_nowrap()
                .cursor_pointer()
                .text_color(if sort_col == FileSortColumn::Directory { fg } else { muted })
                .on_click(cx.listener(|this, _, _, cx| {
                    this.toggle_file_sort(FileSortColumn::Directory, cx);
                }))
                .child(format!("{}{}", t("files.col_relative_dir"), sort_arrow(FileSortColumn::Directory))),
        )
}
