mod journal;
mod stashes;

use crate::state::{FocusedPane, PathFinderApp, RightLowerTab};
use crate::theme_bridge::color_to_hsla;
use crate::ui::working_tree::pane_header_with_slot;
use gpui_kit::component::VirtualListScrollHandle;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, MouseButton, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use std::rc::Rc;

/// Right Bottom Pane: Journal (current branch history) & Stashes switcher.
/// - Journal commit: virtualized infinite scroll; single-click selects, double-click opens
///   Commit Log Inspector, right-click opens full Commit context menu.
/// - Stash: double-click previews diff, right-click opens full Stash context menu.
pub fn render_journal_stashes_pane(
    app: &mut PathFinderApp,
    _window: &mut Window,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let p = app.palette.clone();
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();

    let bg = color_to_hsla(p.sidebar_bg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);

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
    } else {
        format!("{} ({journal_len})", t("pane.journal"))
    };

    let tab_bar = div()
        .h(px(24.0))
        .w_full()
        .px(px(6.0))
        .flex()
        .items_center()
        .gap(px(4.0))
        .bg(color_to_hsla(p.panel_bg))
        .border_b_1()
        .border_color(border)
        .child(
            div()
                .id("rl-journal")
                .debug_selector(|| "rl-journal".to_string())
                .px(px(5.0))
                .py(px(1.5))
                .rounded(px(3.0))
                .cursor_pointer()
                .text_xs()
                .whitespace_nowrap()
                .bg(if active_tab == RightLowerTab::Journal {
                    accent
                } else {
                    gpui_kit::transparent_black()
                })
                .text_color(if active_tab == RightLowerTab::Journal {
                    accent_fg
                } else {
                    muted
                })
                .on_click(cx.listener(|this, _, w, cx| {
                    this.focus_pane(FocusedPane::Journal, w, cx);
                    if let Some(tab) = this.active_tab_mut() {
                        tab.right_lower_tab = RightLowerTab::Journal;
                    }
                    cx.notify();
                }))
                .child(journal_tab_label),
        )
        .child(
            div()
                .id("rl-stashes")
                .debug_selector(|| "rl-stashes".to_string())
                .px(px(5.0))
                .py(px(1.5))
                .rounded(px(3.0))
                .cursor_pointer()
                .text_xs()
                .whitespace_nowrap()
                .bg(if active_tab == RightLowerTab::Stashes {
                    accent
                } else {
                    gpui_kit::transparent_black()
                })
                .text_color(if active_tab == RightLowerTab::Stashes {
                    accent_fg
                } else {
                    muted
                })
                .on_click(cx.listener(|this, _, w, cx| {
                    this.focus_pane(FocusedPane::Journal, w, cx);
                    if let Some(tab) = this.active_tab_mut() {
                        tab.right_lower_tab = RightLowerTab::Stashes;
                    }
                    cx.notify();
                }))
                .child(format!("{} ({})", t("pane.stashes"), stash_rows.len())),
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
                .p(px(4.0))
                .flex()
                .flex_col()
                .gap(px(2.0))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, w, cx| this.focus_pane(FocusedPane::Journal, w, cx)),
                );
            stashes::append_stash_rows(
                stash_body,
                &stash_rows,
                previewing_stash.as_deref(),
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
        .child(pane_header_with_slot(t("pane.history"), &p, None))
        .child(tab_bar)
        .child(body)
}
