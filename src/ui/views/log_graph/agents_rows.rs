use crate::foundation::PathFinderPalette;
use crate::state::{ContextMenuTarget, PathFinderApp, RepoTabState, linked_worktrees};
use crate::theme_bridge::color_to_hsla;
use crate::ui::working_tree::{
    HistoryCheckState, render_history_checkbox, render_history_checkbox_state, render_history_checkbox_with_debug,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::{
    AnyElement, Context, FontWeight, InteractiveElement, IntoElement, MouseButton, MouseDownEvent, ParentElement,
    SharedString, StatefulInteractiveElement, Styled, div, prelude::FluentBuilder as _, px, rems,
};
use std::path::PathBuf;

pub(super) fn render_header(
    app: &PathFinderApp,
    total: usize,
    selected: usize,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> AnyElement {
    let fg = color_to_hsla(p.sidebar_fg);
    let header_fg = color_to_hsla(p.tab_active_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let hover = color_to_hsla(p.list_hover_bg);

    let all = total > 0 && total == selected;
    let header_state = if all {
        HistoryCheckState::Checked
    } else if selected > 0 {
        HistoryCheckState::Partial
    } else {
        HistoryCheckState::Unchecked
    };
    let toggle = render_history_checkbox_state("agent-check-all".into(), header_state, p, cx, move |app, cx| {
        app.set_all_agent_worktrees(!all, cx)
    });

    div()
        .h(px(26.0))
        .w_full()
        .px(px(6.0))
        .flex()
        .items_center()
        .justify_between()
        .bg(color_to_hsla(p.panel_bg))
        .border_b_1()
        .border_color(border)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(5.0))
                .min_w(px(0.0))
                .overflow_hidden()
                .child(toggle)
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(header_fg)
                        .whitespace_nowrap()
                        .child(app.t("agents.worktrees").to_string()),
                )
                .when(total > 0, |el| {
                    el.child(div().text_color(muted).whitespace_nowrap().child(format!("({selected}/{total})")))
                }),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(2.0))
                .flex_shrink_0()
                .child(
                    div()
                        .id("agents-wt-refresh")
                        .debug_selector(|| "agents-wt-refresh".to_string())
                        .px(px(4.0))
                        .py(px(2.0))
                        .rounded(px(3.0))
                        .cursor_pointer()
                        .hover(move |s| s.bg(hover))
                        .on_click(cx.listener(|this, _, _, cx| this.refresh_active_repo(cx)))
                        .child(Icon::new(IconName::RefreshCw).size(px(11.0)).text_color(muted)),
                )
                .child(
                    div()
                        .id("agents-wt-add")
                        .debug_selector(|| "agents-wt-add".to_string())
                        .px(px(4.0))
                        .py(px(2.0))
                        .rounded(px(3.0))
                        .cursor_pointer()
                        .hover(move |s| s.bg(hover))
                        .on_click(cx.listener(|this, _, w, cx| this.open_worktrees_modal(w, cx)))
                        .child(Icon::new(IconName::Plus).size(px(12.0)).text_color(fg)),
                ),
        )
        .into_any_element()
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_folder_row(
    tab: &RepoTabState,
    f_idx: usize,
    key: String,
    label: String,
    depth: usize,
    expanded: bool,
    descendants: Vec<PathBuf>,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> AnyElement {
    let fg = color_to_hsla(p.sidebar_fg);
    let muted = color_to_hsla(p.muted_fg);
    let hover = color_to_hsla(p.list_hover_bg);

    let checked_count = descendants
        .iter()
        .filter(|path| tab.checked_worktrees.as_ref().is_none_or(|paths| paths.contains(*path)))
        .count();
    let folder_all = !descendants.is_empty() && checked_count == descendants.len();
    let folder_state = if folder_all {
        HistoryCheckState::Checked
    } else if checked_count > 0 {
        HistoryCheckState::Partial
    } else {
        HistoryCheckState::Unchecked
    };
    let dbg_key = key.replace('/', "-");
    let dbg_row = format!("agent-folder-{dbg_key}");
    let key_click = key.clone();
    let key_ctx = key;
    let label_ctx = label.clone();
    let descendants_chk = descendants.clone();
    let descendants_ctx = descendants;
    let checkbox = render_history_checkbox_with_debug(
        format!("agent-folder-chk-{f_idx}"),
        format!("agent-folder-check-{dbg_key}"),
        folder_state,
        p,
        cx,
        move |app, cx| app.set_agent_worktrees(&descendants_chk, !folder_all, cx),
    );

    div()
        .id(SharedString::from(format!("agent-folder-{f_idx}")))
        .debug_selector(move || dbg_row)
        .flex_shrink_0()
        .w_full()
        .pl(px(4.0 + depth as f32 * 14.0))
        .pr(px(6.0))
        .py(px(3.0))
        .rounded(px(3.0))
        .flex()
        .items_center()
        .gap(px(4.0))
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
        .on_click(cx.listener(move |this, _, _, cx| {
            this.toggle_agent_worktree_folder(&key_click, cx);
        }))
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(move |this, evt: &MouseDownEvent, _, cx| {
                cx.stop_propagation();
                this.open_context_menu(
                    ContextMenuTarget::WorktreeFolder {
                        key: key_ctx.clone(),
                        label: label_ctx.clone(),
                        expanded,
                        descendants: descendants_ctx.clone(),
                    },
                    evt.position,
                    cx,
                );
            }),
        )
        .child(checkbox)
        .child(
            Icon::new(if expanded { IconName::ChevronDown } else { IconName::ChevronRight })
                .size(px(11.0))
                .text_color(muted),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .flex()
                .items_center()
                .overflow_hidden()
                .whitespace_nowrap()
                .child(div().text_color(fg).child(label))
                .child(div().text_color(muted).child("/")),
        )
        .into_any_element()
}

pub(super) fn render_worktree_row(
    tab: &RepoTabState,
    index: usize,
    label: String,
    depth: usize,
    path: PathBuf,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> AnyElement {
    let muted = color_to_hsla(p.muted_fg);
    let hover = color_to_hsla(p.list_hover_bg);
    let mod_fg = color_to_hsla(p.git_modified);
    let out_fg = color_to_hsla(p.outgoing_fg);

    let checked = tab.checked_worktrees.as_ref().is_none_or(|paths| paths.contains(&path));
    let info = linked_worktrees(&tab.worktrees).find(|t| t.path == path);
    let branch = info.and_then(|t| t.branch.clone());
    let is_locked = info.is_some_and(|t| t.is_locked);
    let summary = tab.worktree_summaries.get(&path).cloned().unwrap_or_default();
    let path_chk = path.clone();
    let path_focus = path.clone();
    let path_ctx = path;
    let label_ctx = label.clone();
    let checkbox = render_history_checkbox(format!("agent-check-{index}"), checked, p, cx, move |app, cx| {
        app.toggle_agent_worktree(&path_chk, cx)
    });

    div()
        .id(("agent-tree", index))
        .debug_selector(move || format!("agent-tree-{index}"))
        .flex_shrink_0()
        .w_full()
        .pl(px(4.0 + depth as f32 * 14.0))
        .pr(px(6.0))
        .py(px(3.0))
        .rounded(px(3.0))
        .flex()
        .items_center()
        .gap(px(4.0))
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
        .on_click(cx.listener(move |this, _, _, cx| {
            this.focus_agent_worktree_head(&path_focus, cx);
        }))
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(move |this, evt: &MouseDownEvent, _, cx| {
                cx.stop_propagation();
                this.open_context_menu(
                    ContextMenuTarget::Worktree {
                        path: path_ctx.clone(),
                        name: label_ctx.clone(),
                        branch: branch.clone(),
                        is_locked,
                    },
                    evt.position,
                    cx,
                );
            }),
        )
        .child(checkbox)
        .child(div().flex_1().min_w(px(0.0)).truncate().child(label))
        .when(is_locked || summary.dirty_count > 0 || summary.ahead_count > 0, |el| {
            el.child(
                div()
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .gap(px(4.0))
                    .text_size(rems(0.6875))
                    .when(is_locked, |b| {
                        b.child(
                            div()
                                .debug_selector(move || format!("agent-tree-locked-{index}"))
                                .text_color(muted)
                                .child("🔒"),
                        )
                    })
                    .when(summary.dirty_count > 0, |b| {
                        b.child(
                            div()
                                .debug_selector(move || format!("agent-tree-dirty-{index}"))
                                .text_color(mod_fg)
                                .child(format!("*{}", summary.dirty_count)),
                        )
                    })
                    .when(summary.ahead_count > 0, |b| {
                        b.child(
                            div()
                                .debug_selector(move || format!("agent-tree-ahead-{index}"))
                                .text_color(out_fg)
                                .child(format!("↑{}", summary.ahead_count)),
                        )
                    }),
            )
        })
        .into_any_element()
}
