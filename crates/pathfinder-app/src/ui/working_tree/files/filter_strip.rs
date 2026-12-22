use crate::assets::PathfinderIcon;
use crate::state::{FilesStatusFilter, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{AppCtxFn, pf_icon};
use gpui_kit::{
    AnyElement, Context, InteractiveElement, IntoElement, MouseButton, ParentElement,
    StatefulInteractiveElement, Styled, deferred, div, prelude::FluentBuilder as _, px, rems,
};
use pathfinder_core::{Catalog, ChangesScope, PathFinderPalette};

/// Compact counter pill bar (`All`, `Modified`, `Added`, `Deleted`, `Conflicted`)
/// plus `List` view menu controlling `ChangesScope` and `Group by Directory`.
pub(super) fn render_status_filter_strip(
    app: &PathFinderApp,
    counts: (usize, usize, usize, usize, usize),
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> AnyElement {
    let (total, modified, added, deleted, conflicted) = counts;
    let active_filter = app.files_status_filter;
    let scope = app.settings.changes_scope;
    let grouped = app.settings.changes_group_directories;
    let menu_open = app.files_view_menu_open;
    let t = |k: &str| cat.t(k).to_string();

    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let hover = color_to_hsla(p.list_hover_bg);
    let sel_bg = color_to_hsla(p.list_active_selection_bg);
    let menu_bg = color_to_hsla(p.menu_bg);
    let accent = color_to_hsla(p.accent_blue);
    let radius = px(f32::from(p.control_radius_px));

    let pill = |id: &'static str,
                label: String,
                filter: FilesStatusFilter,
                dot_color: Option<gpui_kit::Hsla>| {
        let on = active_filter == filter;
        div()
            .id(id)
            .debug_selector(move || id.to_string())
            .px(px(6.0))
            .py(px(1.5))
            .rounded(radius)
            .border_1()
            .border_color(if on { accent } else { border.opacity(0.6) })
            .bg(if on {
                sel_bg
            } else {
                gpui_kit::transparent_black()
            })
            .text_size(rems(0.6875))
            .text_color(if on { fg } else { muted })
            .cursor_pointer()
            .flex()
            .items_center()
            .gap(px(4.0))
            .hover(move |s| s.bg(hover))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.files_status_filter = filter;
                cx.notify();
            }))
            .when_some(dot_color, |el, col| {
                el.child(div().w(px(6.0)).h(px(6.0)).rounded(px(3.0)).bg(col))
            })
            .child(label)
    };

    let pills_row = div()
        .flex()
        .items_center()
        .gap(px(4.0))
        .overflow_hidden()
        .child(pill(
            "files-pill-all",
            cat.tf("files.pill_all", &[("count", &total.to_string())]),
            FilesStatusFilter::All,
            None,
        ))
        .child(pill(
            "files-pill-modified",
            cat.tf("files.pill_modified", &[("count", &modified.to_string())]),
            FilesStatusFilter::Modified,
            Some(color_to_hsla(p.git_modified)),
        ))
        .child(pill(
            "files-pill-added",
            cat.tf("files.pill_added", &[("count", &added.to_string())]),
            FilesStatusFilter::Added,
            Some(color_to_hsla(p.git_added)),
        ))
        .child(pill(
            "files-pill-deleted",
            cat.tf("files.pill_deleted", &[("count", &deleted.to_string())]),
            FilesStatusFilter::Deleted,
            Some(color_to_hsla(p.git_deleted)),
        ))
        .child(pill(
            "files-pill-conflicted",
            cat.tf(
                "files.pill_conflicted",
                &[("count", &conflicted.to_string())],
            ),
            FilesStatusFilter::Conflicted,
            Some(color_to_hsla(p.git_conflict)),
        ));

    let view_btn = div()
        .relative()
        .child(
            div()
                .id("files-view-menu-btn")
                .debug_selector(|| "files-view-menu-btn".to_string())
                .px(px(6.0))
                .py(px(2.0))
                .rounded(radius)
                .cursor_pointer()
                .flex()
                .items_center()
                .gap(px(4.0))
                .text_size(rems(0.6875))
                .text_color(if menu_open { fg } else { muted })
                .bg(if menu_open {
                    hover
                } else {
                    gpui_kit::transparent_black()
                })
                .hover(move |s| s.bg(hover))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(cx.listener(|this, _, _, cx| {
                    this.files_view_menu_open = !this.files_view_menu_open;
                    this.journal_view_menu_open = false;
                    cx.notify();
                }))
                .child(pf_icon(
                    PathfinderIcon::List,
                    12.0,
                    if menu_open { fg } else { muted },
                ))
                .child(t("files.view_options")),
        )
        .when(menu_open, |el| {
            let item = |id: &'static str, label: String, checked: bool, on_tap: AppCtxFn| {
                div()
                    .id(id)
                    .debug_selector(move || id.to_string())
                    .px(px(8.0))
                    .py(px(4.0))
                    .rounded(px(3.0))
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .text_xs()
                    .text_color(fg)
                    .hover(move |s| s.bg(hover))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(cx.listener(move |this, _, _, cx| on_tap(this, cx)))
                    .child(label)
                    .child(
                        div()
                            .text_color(accent)
                            .child(if checked { "✓" } else { "" }),
                    )
            };
            el.child(deferred(
                div()
                    .id("files-view-menu-popup")
                    .debug_selector(|| "files-view-menu-popup".to_string())
                    .absolute()
                    .right_0()
                    .top(px(22.0))
                    .w(px(210.0))
                    .p(px(4.0))
                    .rounded(radius)
                    .bg(menu_bg)
                    .border_1()
                    .border_color(border)
                    .shadow_md()
                    .flex()
                    .flex_col()
                    .gap(px(1.0))
                    .child(item(
                        "files-scope-all",
                        t("files.scope_all"),
                        scope == ChangesScope::AllChanges,
                        Box::new(|a, cx| {
                            a.settings.changes_scope = ChangesScope::AllChanges;
                            a.files_view_menu_open = false;
                            a.persist_settings();
                            cx.notify();
                        }),
                    ))
                    .child(item(
                        "files-scope-wt",
                        t("files.scope_working_tree"),
                        scope == ChangesScope::WorkingTreeOnly,
                        Box::new(|a, cx| {
                            a.settings.changes_scope = ChangesScope::WorkingTreeOnly;
                            a.files_view_menu_open = false;
                            a.persist_settings();
                            cx.notify();
                        }),
                    ))
                    .child(item(
                        "files-scope-staged",
                        t("files.scope_staged"),
                        scope == ChangesScope::StagedOnly,
                        Box::new(|a, cx| {
                            a.settings.changes_scope = ChangesScope::StagedOnly;
                            a.files_view_menu_open = false;
                            a.persist_settings();
                            cx.notify();
                        }),
                    ))
                    .child(div().my(px(2.0)).h(px(1.0)).w_full().bg(border))
                    .child(item(
                        "files-group-dirs",
                        t("files.group_by_directory"),
                        grouped,
                        Box::new(|a, cx| {
                            a.settings.changes_group_directories =
                                !a.settings.changes_group_directories;
                            a.files_view_menu_open = false;
                            a.persist_settings();
                            cx.notify();
                        }),
                    )),
            ))
        });

    div()
        .relative()
        .h(px(24.0))
        .w_full()
        .px(px(8.0))
        .bg(color_to_hsla(p.panel_bg))
        .border_b_1()
        .border_color(border)
        .flex()
        .items_center()
        .justify_between()
        .gap(px(6.0))
        .child(pills_row)
        .child(view_btn)
        .into_any_element()
}
