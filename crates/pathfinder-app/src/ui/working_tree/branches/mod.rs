mod list_rows;
mod local_row;
mod ref_check;
mod rows;

use crate::state::{ActiveModal, FocusedPane, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::working_tree::{PaneTabSpec, render_pane_tab_header};
use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{Icon, Sizable, VirtualListScrollHandle, v_virtual_list};
use gpui_kit::{
    Context, InteractiveElement, IntoElement, MouseButton, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use list_rows::build_branch_rows;
use pathfinder_core::Perspective;
use std::rc::Rc;

/// Virtualized Left Pane: Collapsible Tree (`Local Branches`, configured remotes with URLs,
/// and `Tags` collapsed by default). In `Perspective::LogGraph`, every ref carries a
/// filter checkbox plus a top `HEAD` node matching the desktop reference layout.
pub fn render_branches_pane(
    app: &mut PathFinderApp,
    _window: &mut Window,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let p = app.palette.clone();
    let cat = app.catalog.clone();
    let title = cat.t("pane.branches").to_string();
    let bg = color_to_hsla(p.sidebar_bg);
    let fg = color_to_hsla(p.sidebar_fg);
    let muted = color_to_hsla(p.muted_fg);
    let hover = color_to_hsla(p.list_hover_bg);
    let border = color_to_hsla(p.border);

    let filter = app
        .branch_filter_input
        .read(cx)
        .value()
        .trim()
        .to_lowercase();
    let include_head = app.perspective == Perspective::LogGraph;

    let (rows_rc, row_sizes, scroll_handle) = match app.active_tab_mut() {
        Some(t) => {
            let (rows, sizes, _counts) = t.get_filtered_branches(&filter, include_head, &cat);
            (rows, sizes, t.branches_scroll_handle.clone())
        }
        None => (
            Rc::new(Vec::new()),
            Rc::new(Vec::new()),
            VirtualListScrollHandle::new(),
        ),
    };

    let add_btn = div()
        .id("branches-add-btn")
        .w(px(20.0))
        .h(px(20.0))
        .rounded(px(3.0))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
        .on_click(cx.listener(|this, _, w, cx| {
            this.open_modal_with_defaults(
                ActiveModal::CreateBranch,
                ("Branch name", ""),
                ("Start point", "HEAD"),
                ("", ""),
                w,
                cx,
            );
        }))
        .child(
            Icon::new(IconName::GitBranchPlus)
                .size(px(12.0))
                .text_color(fg),
        )
        .into_any_element();

    let focused = app.focused_pane == FocusedPane::Branches;
    let header = render_pane_tab_header(
        vec![PaneTabSpec {
            id: "pane-tab-branches",
            label: title,
            active: true,
            on_select: Some(Box::new(|a, cx| {
                a.focused_pane = FocusedPane::Branches;
                cx.notify();
            })),
            on_close: Some(Box::new(|a, cx| {
                a.settings.pane_visibility.branches = false;
                a.persist_settings();
                cx.notify();
            })),
        }],
        focused,
        Some(add_btn),
        &p,
        cx,
    );

    let empty_lbl = cat.t("branches.empty").to_string();
    let body: gpui_kit::AnyElement = if rows_rc.is_empty() {
        div()
            .flex_1()
            .w_full()
            .p(px(10.0))
            .text_xs()
            .text_color(muted)
            .child(empty_lbl)
            .into_any_element()
    } else {
        let vlist = v_virtual_list(
            cx.entity(),
            "branches-vlist",
            row_sizes,
            move |this, range, _window, cx| build_branch_rows(this, range, &rows_rc, cx),
        )
        .track_scroll(&scroll_handle);

        div()
            .id("branches-scroll-container")
            .relative()
            .flex_1()
            .w_full()
            .overflow_hidden()
            .bg(bg)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, w, cx| this.focus_pane(FocusedPane::Branches, w, cx)),
            )
            .child(vlist)
            .vertical_scrollbar(&scroll_handle)
            .into_any_element()
    };

    div()
        .debug_selector(|| "pane-branches".to_string())
        .size_full()
        .flex()
        .flex_col()
        .bg(bg)
        .child(header)
        .child(
            div()
                .px(px(6.0))
                .py(px(4.0))
                .border_b_1()
                .border_color(border)
                .child(Input::new(&app.branch_filter_input).small()),
        )
        .child(body)
}
