use crate::state::{ColumnResizeTarget, FileSortColumn, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{AppCtxFn, col_resize_handle};
use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder as _, px, rems,
};
use pathfinder_core::{Catalog, FileFilterSettings, PathFinderPalette};

fn icon_filter_btn(
    id: &'static str,
    icon: IconName,
    tip: String,
    active: bool,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
    on_tap: AppCtxFn,
) -> AnyElement {
    let fg = color_to_hsla(p.tab_active_fg);
    let muted = color_to_hsla(p.muted_fg);
    let accent = color_to_hsla(p.accent_blue);
    let hover = color_to_hsla(p.list_hover_bg);

    div()
        .id(id)
        .debug_selector(move || id.to_string())
        .relative()
        .w(px(21.0))
        .h(px(22.0))
        .rounded(px(3.0))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
        .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
        .on_click(cx.listener(move |this, _, _, cx| on_tap(this, cx)))
        .child(
            Icon::new(icon)
                .size(px(12.0))
                .text_color(if active { fg } else { muted }),
        )
        .when(active, |el| {
            el.child(
                div()
                    .absolute()
                    .bottom_0()
                    .left(px(3.0))
                    .right(px(3.0))
                    .h(px(2.0))
                    .bg(accent),
            )
        })
        .into_any_element()
}

pub(super) fn render_header_controls(
    app: &PathFinderApp,
    ff: &FileFilterSettings,
    use_regex: bool,
    hidden_count: usize,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> AnyElement {
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.tab_active_fg);
    let muted = color_to_hsla(p.muted_fg);
    let accent = color_to_hsla(p.accent_blue);
    let hover = color_to_hsla(p.list_hover_bg);
    let border = color_to_hsla(p.border);

    let hidden_lbl = if hidden_count > 0 {
        let cnt = hidden_count.to_string();
        Some(cat.tf("files.hidden_count", &[("count", &cnt)]))
    } else {
        None
    };

    let regex_tip = t("files.regex_filter");

    div()
        .flex()
        .items_center()
        .gap(px(4.0))
        .when_some(hidden_lbl, |el, txt| {
            el.child(
                div()
                    .text_size(rems(0.6875))
                    .text_color(muted)
                    .whitespace_nowrap()
                    .pr(px(4.0))
                    .child(txt),
            )
        })
        .child(
            div()
                .w(px(138.0))
                .child(Input::new(&app.file_filter_input).xsmall()),
        )
        .child(
            div()
                .id("flt-btn-regex")
                .debug_selector(|| "flt-btn-regex".to_string())
                .relative()
                .h(px(22.0))
                .px(px(5.0))
                .rounded(px(3.0))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .font_family("Consolas")
                .text_xs()
                .text_color(if use_regex { fg } else { muted })
                .hover(move |s| s.bg(hover))
                .tooltip(move |window, cx| Tooltip::new(regex_tip.clone()).build(window, cx))
                .on_click(cx.listener(|a, _, _, cx| {
                    a.settings.file_filter_regex = !a.settings.file_filter_regex;
                    a.persist_settings();
                    cx.notify();
                }))
                .child(".*")
                .when(use_regex, |el| {
                    el.child(
                        div()
                            .absolute()
                            .bottom_0()
                            .left(px(3.0))
                            .right(px(3.0))
                            .h(px(2.0))
                            .bg(accent),
                    )
                }),
        )
        .child(div().w(px(1.0)).h(px(14.0)).bg(border))
        // 9 crisp icon-only filter toggles with bottom accent underline when active
        .child(icon_filter_btn(
            "flt-btn-sep",
            IconName::Layers,
            t("menu.view.separate_wt_index"),
            ff.separate_working_tree_and_index,
            p,
            cx,
            Box::new(|a, cx| {
                a.settings.file_filters.separate_working_tree_and_index =
                    !a.settings.file_filters.separate_working_tree_and_index;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(icon_filter_btn(
            "flt-btn-rec",
            IconName::FolderTree,
            t("menu.view.files_from_subdirs"),
            ff.recursive_subdirectories,
            p,
            cx,
            Box::new(|a, cx| {
                a.settings.file_filters.recursive_subdirectories =
                    !a.settings.file_filters.recursive_subdirectories;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(icon_filter_btn(
            "flt-btn-unch",
            IconName::FileCheck,
            t("menu.view.show_unchanged"),
            ff.show_unchanged,
            p,
            cx,
            Box::new(|a, cx| {
                a.settings.file_filters.show_unchanged = !a.settings.file_filters.show_unchanged;
                a.persist_settings();
                a.refresh_active_repo(cx);
            }),
        ))
        .child(icon_filter_btn(
            "flt-btn-untr",
            IconName::FilePlus,
            t("menu.view.show_untracked"),
            ff.show_untracked,
            p,
            cx,
            Box::new(|a, cx| {
                a.settings.file_filters.show_untracked = !a.settings.file_filters.show_untracked;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(icon_filter_btn(
            "flt-btn-ign",
            IconName::EyeOff,
            t("menu.view.show_ignored"),
            ff.show_ignored,
            p,
            cx,
            Box::new(|a, cx| {
                a.settings.file_filters.show_ignored = !a.settings.file_filters.show_ignored;
                a.persist_settings();
                a.refresh_active_repo_with_recount(false, cx);
            }),
        ))
        .child(icon_filter_btn(
            "flt-btn-assume",
            IconName::FileText,
            t("menu.view.show_assume_unchanged"),
            ff.show_assume_unchanged,
            p,
            cx,
            Box::new(|a, cx| {
                a.settings.file_filters.show_assume_unchanged =
                    !a.settings.file_filters.show_assume_unchanged;
                a.persist_settings();
                a.refresh_active_repo_with_recount(false, cx);
            }),
        ))
        .child(icon_filter_btn(
            "flt-btn-skip",
            IconName::FileX,
            t("menu.view.show_skipped"),
            ff.show_skipped,
            p,
            cx,
            Box::new(|a, cx| {
                a.settings.file_filters.show_skipped = !a.settings.file_filters.show_skipped;
                a.persist_settings();
                a.refresh_active_repo_with_recount(false, cx);
            }),
        ))
        .child(icon_filter_btn(
            "flt-btn-ren",
            IconName::FileSymlink,
            t("menu.view.show_rename_sources"),
            ff.show_rename_sources,
            p,
            cx,
            Box::new(|a, cx| {
                a.settings.file_filters.show_rename_sources =
                    !a.settings.file_filters.show_rename_sources;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(icon_filter_btn(
            "flt-btn-sub",
            IconName::FolderGit,
            t("menu.view.show_submodules"),
            ff.show_submodules,
            p,
            cx,
            Box::new(|a, cx| {
                a.settings.file_filters.show_submodules = !a.settings.file_filters.show_submodules;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(div().w(px(1.0)).h(px(14.0)).bg(border))
        .child(
            div()
                .id("files-stage-all")
                .px(px(4.0))
                .py(px(1.0))
                .rounded(px(3.0))
                .cursor_pointer()
                .text_size(rems(0.6875))
                .text_color(color_to_hsla(p.git_added))
                .hover(move |s| s.bg(hover))
                .on_click(cx.listener(|this, _, _, cx| this.stage_all(cx)))
                .child(t("files.stage_all")),
        )
        .child(
            div()
                .id("files-unstage-all")
                .px(px(4.0))
                .py(px(1.0))
                .rounded(px(3.0))
                .cursor_pointer()
                .text_size(rems(0.6875))
                .text_color(muted)
                .hover(move |s| s.bg(hover))
                .on_click(cx.listener(|this, _, _, cx| this.unstage_all(cx)))
                .child(t("files.unstage_all")),
        )
        .into_any_element()
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_col_header(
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
        if sort_col == col {
            if sort_asc { " ▲" } else { " ▼" }
        } else {
            ""
        }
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
                .text_color(if sort_col == FileSortColumn::Name {
                    fg
                } else {
                    muted
                })
                .on_click(cx.listener(|this, _, _, cx| {
                    this.toggle_file_sort(FileSortColumn::Name, cx);
                }))
                .child(format!(
                    "{}{}",
                    t("files.col_name"),
                    sort_arrow(FileSortColumn::Name)
                )),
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
                .text_color(if sort_col == FileSortColumn::State {
                    fg
                } else {
                    muted
                })
                .on_click(cx.listener(|this, _, _, cx| {
                    this.toggle_file_sort(FileSortColumn::State, cx);
                }))
                .child(format!(
                    "{}{}",
                    t("files.col_state"),
                    sort_arrow(FileSortColumn::State)
                )),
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
                .text_color(if sort_col == FileSortColumn::Directory {
                    fg
                } else {
                    muted
                })
                .on_click(cx.listener(|this, _, _, cx| {
                    this.toggle_file_sort(FileSortColumn::Directory, cx);
                }))
                .child(format!(
                    "{}{}",
                    t("files.col_relative_dir"),
                    sort_arrow(FileSortColumn::Directory)
                )),
        )
}
