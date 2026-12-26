#[path = "agents_rows.rs"]
mod rows;

use crate::state::{AgentWorktreeRow, PathFinderApp, build_agent_worktree_rows, linked_worktrees};
use crate::theme_bridge::color_to_hsla;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled, div, px,
};

pub(super) fn sidebar(app: &PathFinderApp, cx: &mut Context<PathFinderApp>) -> impl IntoElement + use<> {
    let p = &app.palette;
    let bg = color_to_hsla(p.sidebar_bg);
    let fg = color_to_hsla(p.sidebar_fg);
    let muted = color_to_hsla(p.muted_fg);
    let scroll = app.agents_worktrees_scroll.clone();

    let mut total = 0usize;
    let mut selected = 0usize;
    let mut list = div()
        .id("agents-worktrees")
        .debug_selector(|| "agents-worktrees".to_string())
        .size_full()
        .overflow_y_scroll()
        .track_scroll(&scroll)
        .p(px(4.0))
        .pr(px(12.0))
        .flex()
        .flex_col()
        .gap(px(1.0));

    if let Some(tab) = app.active_tab() {
        for tree in linked_worktrees(&tab.worktrees) {
            total += 1;
            if tab.checked_worktrees.as_ref().is_none_or(|paths| paths.contains(&tree.path)) {
                selected += 1;
            }
        }
        if total == 0 {
            list = list.child(
                div()
                    .debug_selector(|| "agents-worktrees-empty".to_string())
                    .p(px(8.0))
                    .text_xs()
                    .text_color(muted)
                    .child(app.t("agents.no_worktrees").to_string()),
            );
        } else {
            let mut folder_idx = 0usize;
            for row in build_agent_worktree_rows(&tab.worktrees, &tab.collapsed_worktree_folders) {
                match row {
                    AgentWorktreeRow::Folder { key, label, depth, expanded, descendants } => {
                        let f_idx = folder_idx;
                        folder_idx += 1;
                        list = list.child(rows::render_folder_row(
                            tab,
                            f_idx,
                            key,
                            label,
                            depth,
                            expanded,
                            descendants,
                            p,
                            cx,
                        ));
                    }
                    AgentWorktreeRow::Worktree { index, label, depth, path } => {
                        list = list.child(rows::render_worktree_row(tab, index, label, depth, path, p, cx));
                    }
                }
            }
        }
    }

    let header = rows::render_header(app, total, selected, p, cx);

    div().size_full().text_xs().flex().flex_col().bg(bg).text_color(fg).child(header).child(
        div()
            .id("agents-worktrees-wrap")
            .relative()
            .flex_1()
            .min_h(px(0.0))
            .w_full()
            .overflow_hidden()
            .child(list)
            .vertical_scrollbar(&scroll),
    )
}
