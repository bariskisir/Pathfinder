mod local_row;
mod rows;
mod tab_bar;

use crate::state::{ActiveModal, BranchListRow, BranchesTab, FocusedPane, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::working_tree::pane_header_with_slot;
use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{Icon, Sizable, VirtualListScrollHandle, v_virtual_list};
use gpui_kit::{
    Context, InteractiveElement, IntoElement, MouseButton, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use local_row::render_local_branch_row;
use rows::{render_remote_branch_row, render_tag_row};
use std::rc::Rc;
use tab_bar::render_branches_tab_bar;

/// Virtualized Left Pane: tabbed `Local` | `Remote` | `Tags` view (`Local` open by default).
/// Uses cached O(1) per-frame filtered rows stored on `RepoTabState`.
/// - Single-click selects a branch/tag row.
/// - Double-click checks out / switches to that branch or tag.
/// - Right-click opens full Local Branch / Remote Branch / Tag context menu.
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

    let (active_tab, rows_rc, row_sizes, tab_counts, scroll_handle) = match app.active_tab_mut() {
        Some(t) => {
            let active = t.branches_tab;
            let (rows, sizes, counts) = t.get_filtered_branches(&filter, &cat);
            (
                active,
                rows,
                sizes,
                counts,
                t.branches_scroll_handle.clone(),
            )
        }
        None => (
            BranchesTab::Local,
            Rc::new(Vec::new()),
            Rc::new(Vec::new()),
            (0, 0, 0),
            VirtualListScrollHandle::new(),
        ),
    };

    let add_btn = div()
        .id("branches-add-btn")
        .px(px(4.0))
        .rounded(px(3.0))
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
            cx.entity().clone(),
            "branches-vlist",
            row_sizes,
            move |this, range, _window, cx| {
                let p = this.palette.clone();
                let (selected_branch, selected_tag) = this
                    .active_tab()
                    .map(|t| (t.selected_branch.as_deref(), t.selected_tag.as_deref()))
                    .unwrap_or((None, None));

                let end = range.end.min(rows_rc.len());
                let mut out = Vec::with_capacity(end.saturating_sub(range.start));

                for (idx, row) in rows_rc.iter().enumerate().take(end).skip(range.start) {
                    let el = match row {
                        BranchListRow::LocalBranch {
                            name,
                            is_current,
                            ahead,
                            behind,
                        } => render_local_branch_row(
                            idx,
                            name,
                            *is_current,
                            *ahead,
                            *behind,
                            selected_branch == Some(name.as_str()),
                            &p,
                            cx,
                        )
                        .into_any_element(),
                        BranchListRow::RemoteBranch { name } => render_remote_branch_row(
                            idx,
                            name,
                            selected_branch == Some(name.as_str()),
                            &p,
                            cx,
                        )
                        .into_any_element(),
                        BranchListRow::Tag { name } => {
                            render_tag_row(idx, name, selected_tag == Some(name.as_str()), &p, cx)
                                .into_any_element()
                        }
                    };
                    out.push(el);
                }
                out
            },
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
        .child(pane_header_with_slot(title, &p, Some(add_btn)))
        .child(render_branches_tab_bar(
            active_tab, tab_counts, &p, &cat, cx,
        ))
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
