mod journal;
mod stashes;

use crate::state::{FocusedPane, PathFinderApp, RightLowerTab};
use crate::theme_bridge::color_to_hsla;
use crate::ui::working_tree::{PaneTabSpec, render_pane_tab_header};
use gpui_kit::component::VirtualListScrollHandle;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, MouseButton, ParentElement, Styled, Window, div,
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
        None,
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
