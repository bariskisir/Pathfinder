mod journal;
mod stashes;

use crate::assets::PathfinderIcon;
use crate::state::{FocusedPane, PathFinderApp, RightLowerTab};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{AppCtxFn, pf_icon};
use crate::ui::working_tree::{PaneTabSpec, render_pane_tab_header};
use gpui_kit::component::VirtualListScrollHandle;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, MouseButton, ParentElement,
    StatefulInteractiveElement, Styled, Window, deferred, div, prelude::FluentBuilder as _, px,
    rems,
};
use std::rc::Rc;

/// Right Bottom Full-Width Pane: Tabbed `Journal ×` | `Stashes` matching Screenshots 167–182.
/// - Journal: mini single-lane graph, ref pills, subject (no commit hash), author monogram & human date.
/// - Stashes: unified compact rows with yellow dot, double-click preview, right-click context menu.
pub fn render_journal_stashes_pane(
    app: &mut PathFinderApp,
    _window: &mut Window,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let p = app.palette.clone();
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();

    let bg = color_to_hsla(p.editor_bg);

    let (
        active_tab,
        journal_len,
        journal_has_more,
        journal_row_sizes,
        journal_scroll_handle,
        stash_rows,
        previewing_stash,
    ) = match app.active_tab() {
        Some(tab) => (
            tab.right_lower_tab,
            tab.journal.len(),
            tab.journal_has_more,
            tab.journal_row_sizes.clone(),
            tab.journal_scroll_handle.clone(),
            tab.stashes.clone(),
            tab.previewing_stash.clone(),
        ),
        None => (
            RightLowerTab::Journal,
            0,
            false,
            Rc::new(Vec::new()),
            VirtualListScrollHandle::new(),
            Rc::new(Vec::new()),
            None,
        ),
    };

    let journal_tab_label = if journal_has_more {
        format!("{} ({journal_len}+)", t("pane.journal"))
    } else if journal_len > 0 {
        format!("{} ({journal_len})", t("pane.journal"))
    } else {
        t("pane.journal")
    };
    let stashes_tab_label = if stash_rows.is_empty() {
        t("pane.stashes")
    } else {
        format!("{} ({})", t("pane.stashes"), stash_rows.len())
    };

    let focused = app.focused_pane == FocusedPane::Journal;
    let menu_open = app.journal_view_menu_open;
    let jv = app.settings.journal_view.clone();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let hover = color_to_hsla(p.list_hover_bg);
    let border = color_to_hsla(p.border);
    let menu_bg = color_to_hsla(p.menu_bg);
    let accent = color_to_hsla(p.accent_blue);
    let radius = px(f32::from(p.control_radius_px));

    let view_slot = if active_tab == RightLowerTab::Journal {
        let jv_item = |id: &'static str, label: String, checked: bool, on_tap: AppCtxFn| {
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

        Some(
            div()
                .relative()
                .child(
                    div()
                        .id("jrn-view-menu-btn")
                        .debug_selector(|| "jrn-view-menu-btn".to_string())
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
                            this.journal_view_menu_open = !this.journal_view_menu_open;
                            this.files_view_menu_open = false;
                            cx.notify();
                        }))
                        .child(pf_icon(
                            PathfinderIcon::List,
                            12.0,
                            if menu_open { fg } else { muted },
                        ))
                        .child(t("journal.view_options")),
                )
                .when(menu_open, |el| {
                    el.child(deferred(
                        div()
                            .id("jrn-view-menu-popup")
                            .debug_selector(|| "jrn-view-menu-popup".to_string())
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
                            .child(jv_item(
                                "jrn-opt-graph",
                                t("journal.opt_graph"),
                                jv.show_graph_column,
                                Box::new(|a, cx| {
                                    a.settings.journal_view.show_graph_column =
                                        !a.settings.journal_view.show_graph_column;
                                    a.journal_view_menu_open = false;
                                    a.persist_settings();
                                    cx.notify();
                                }),
                            ))
                            .child(jv_item(
                                "jrn-opt-refs",
                                t("journal.opt_refs"),
                                jv.compact_ref_badges,
                                Box::new(|a, cx| {
                                    a.settings.journal_view.compact_ref_badges =
                                        !a.settings.journal_view.compact_ref_badges;
                                    a.journal_view_menu_open = false;
                                    a.persist_settings();
                                    cx.notify();
                                }),
                            ))
                            .child(jv_item(
                                "jrn-opt-author",
                                t("journal.opt_author"),
                                jv.show_commit_author,
                                Box::new(|a, cx| {
                                    a.settings.journal_view.show_commit_author =
                                        !a.settings.journal_view.show_commit_author;
                                    a.journal_view_menu_open = false;
                                    a.persist_settings();
                                    cx.notify();
                                }),
                            ))
                            .child(jv_item(
                                "jrn-opt-hash",
                                t("journal.opt_hash"),
                                jv.show_commit_hash,
                                Box::new(|a, cx| {
                                    a.settings.journal_view.show_commit_hash =
                                        !a.settings.journal_view.show_commit_hash;
                                    a.journal_view_menu_open = false;
                                    a.persist_settings();
                                    cx.notify();
                                }),
                            ))
                            .child(jv_item(
                                "jrn-opt-date",
                                t("journal.opt_date"),
                                jv.show_commit_date,
                                Box::new(|a, cx| {
                                    a.settings.journal_view.show_commit_date =
                                        !a.settings.journal_view.show_commit_date;
                                    a.journal_view_menu_open = false;
                                    a.persist_settings();
                                    cx.notify();
                                }),
                            )),
                    ))
                })
                .into_any_element(),
        )
    } else {
        None
    };

    let header_bar = render_pane_tab_header(
        vec![
            PaneTabSpec {
                id: "rl-journal",
                label: journal_tab_label,
                active: active_tab == RightLowerTab::Journal,
                on_select: Some(Box::new(|a, cx| {
                    a.focused_pane = FocusedPane::Journal;
                    if let Some(tab) = a.active_tab_mut() {
                        tab.right_lower_tab = RightLowerTab::Journal;
                    }
                    cx.notify();
                })),
                on_close: Some(Box::new(|a, cx| {
                    a.settings.pane_visibility.journal = false;
                    a.persist_settings();
                    cx.notify();
                })),
            },
            PaneTabSpec {
                id: "rl-stashes",
                label: stashes_tab_label,
                active: active_tab == RightLowerTab::Stashes,
                on_select: Some(Box::new(|a, cx| {
                    a.focused_pane = FocusedPane::Journal;
                    if let Some(tab) = a.active_tab_mut() {
                        tab.right_lower_tab = RightLowerTab::Stashes;
                    }
                    cx.notify();
                })),
                on_close: None,
            },
        ],
        focused,
        view_slot,
        &p,
        cx,
    );

    let body: gpui_kit::AnyElement = match active_tab {
        RightLowerTab::Journal => {
            journal::render_journal_list(journal_row_sizes, journal_scroll_handle, &p, &cat, cx)
        }
        RightLowerTab::Stashes => {
            let stash_body = div()
                .id("rl-scroll")
                .flex_1()
                .w_full()
                .overflow_y_scrollbar()
                .bg(bg)
                .flex()
                .flex_col()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, w, cx| this.focus_pane(FocusedPane::Journal, w, cx)),
                );
            stashes::append_stash_rows(
                stash_body,
                &stash_rows,
                previewing_stash.as_deref(),
                &app.settings.date_format,
                &app.settings.time_format,
                app.settings.verbose_dates,
                &p,
                &cat,
                cx,
            )
            .into_any_element()
        }
    };

    div()
        .debug_selector(|| "pane-journal".to_string())
        .size_full()
        .flex()
        .flex_col()
        .bg(bg)
        .child(header_bar)
        .child(body)
}
