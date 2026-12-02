use crate::state::{FileSortColumn, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::AppCtxFn;
use gpui_kit::component::Sizable;
use gpui_kit::component::input::Input;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, px,
};
use pathfinder_core::{Catalog, FileFilterSettings, PathFinderPalette};

pub(super) fn render_filter_bar(
    app: &PathFinderApp,
    ff: &FileFilterSettings,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let t = |k: &str| cat.t(k).to_string();
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);

    let toggle_pill = |id: &'static str, label: String, active: bool, on_tap: AppCtxFn| {
        div()
            .id(id)
            .px(px(6.0))
            .py(px(2.0))
            .rounded(px(3.0))
            .cursor_pointer()
            .text_xs()
            .bg(if active {
                accent
            } else {
                color_to_hsla(p.widget_bg)
            })
            .text_color(if active { accent_fg } else { muted })
            .on_click(cx.listener(move |this, _, _, cx| on_tap(this, cx)))
            .child(label)
    };

    div()
        .h(px(30.0))
        .w_full()
        .px(px(6.0))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(6.0))
        .bg(color_to_hsla(p.panel_bg))
        .border_b_1()
        .border_color(border)
        .child(
            div()
                .w(px(155.0))
                .child(Input::new(&app.file_filter_input).small()),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(4.0))
                .child(toggle_pill(
                    "flt-btn-unch",
                    t("files.unchanged"),
                    ff.show_unchanged,
                    Box::new(|a, cx| {
                        a.settings.file_filters.show_unchanged =
                            !a.settings.file_filters.show_unchanged;
                        a.persist_settings();
                        a.refresh_active_repo(cx);
                    }),
                ))
                .child(toggle_pill(
                    "flt-btn-untr",
                    t("files.untracked"),
                    ff.show_untracked,
                    Box::new(|a, cx| {
                        a.settings.file_filters.show_untracked =
                            !a.settings.file_filters.show_untracked;
                        a.persist_settings();
                        cx.notify();
                    }),
                ))
                .child(toggle_pill(
                    "flt-btn-ign",
                    t("files.ignored"),
                    ff.show_ignored,
                    Box::new(|a, cx| {
                        a.settings.file_filters.show_ignored =
                            !a.settings.file_filters.show_ignored;
                        a.persist_settings();
                        a.refresh_active_repo_with_recount(false, cx);
                    }),
                ))
                .child(toggle_pill(
                    "flt-btn-rec",
                    t("files.recursive"),
                    ff.recursive_subdirectories,
                    Box::new(|a, cx| {
                        a.settings.file_filters.recursive_subdirectories =
                            !a.settings.file_filters.recursive_subdirectories;
                        a.persist_settings();
                        cx.notify();
                    }),
                )),
        )
}

pub(super) fn render_col_header(
    sort_col: FileSortColumn,
    sort_asc: bool,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let t = |k: &str| cat.t(k).to_string();
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);

    let sort_arrow = |col: FileSortColumn| -> &'static str {
        if sort_col == col {
            if sort_asc { " ▲" } else { " ▼" }
        } else {
            ""
        }
    };

    div()
        .h(px(22.0))
        .w_full()
        .px(px(8.0))
        .flex()
        .items_center()
        .gap(px(6.0))
        .bg(color_to_hsla(p.sidebar_bg))
        .border_b_1()
        .border_color(border)
        .text_xs()
        .text_color(muted)
        .child(
            div()
                .id("sort-st")
                .w(px(26.0))
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.toggle_file_sort(FileSortColumn::State, cx);
                }))
                .child(format!(
                    "{}{}",
                    t("files.col_status"),
                    sort_arrow(FileSortColumn::State)
                )),
        )
        .child(
            div()
                .id("sort-name")
                .w(px(180.0))
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.toggle_file_sort(FileSortColumn::Name, cx);
                }))
                .child(format!(
                    "{}{}",
                    t("files.col_name"),
                    sort_arrow(FileSortColumn::Name)
                )),
        )
        .child(
            div()
                .id("sort-dir")
                .flex_1()
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.toggle_file_sort(FileSortColumn::Directory, cx);
                }))
                .child(format!(
                    "{}{}",
                    t("files.col_dir"),
                    sort_arrow(FileSortColumn::Directory)
                )),
        )
        .child(div().w(px(74.0)).child(t("files.col_index")))
        .child(div().w(px(86.0)).child(t("files.col_local")))
}
