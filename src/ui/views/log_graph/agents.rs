use crate::state::{PathFinderApp, linked_worktrees};
use crate::theme_bridge::color_to_hsla;
use crate::ui::working_tree::render_history_checkbox;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled, div, px,
};

pub(super) fn sidebar(app: &PathFinderApp, cx: &mut Context<PathFinderApp>) -> impl IntoElement + use<> {
    let p = &app.palette;
    let mut total = 0;
    let mut selected = 0;
    let mut list = div()
        .id("agents-worktrees")
        .debug_selector(|| "agents-worktrees".to_string())
        .flex_1()
        .overflow_y_scroll();
    if let Some(tab) = app.active_tab() {
        for (index, tree) in linked_worktrees(&tab.worktrees).enumerate() {
            let path = tree.path.clone();
            let title = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
            let checked = tab.checked_worktrees.as_ref().is_none_or(|paths| paths.contains(&path));
            total += 1;
            selected += usize::from(checked);
            let checkbox =
                render_history_checkbox(format!("agent-check-{index}"), checked, p, cx, move |app, cx| {
                    app.toggle_agent_worktree(&path, cx)
                });
            list = list.child(
                div()
                    .id(("agent-tree", index))
                    .debug_selector(move || format!("agent-tree-{index}"))
                    .w_full()
                    .pl(px(4.0))
                    .pr(px(6.0))
                    .py(px(3.0))
                    .flex()
                    .items_center()
                    .gap(px(4.0))
                    .child(checkbox)
                    .child(div().flex_1().truncate().child(title)),
            );
        }
    }
    let all = total > 0 && total == selected;
    let toggle = render_history_checkbox("agent-check-all".into(), all, p, cx, move |app, cx| {
        app.set_all_agent_worktrees(!all, cx)
    });
    div()
        .size_full()
        .text_xs()
        .flex()
        .flex_col()
        .bg(color_to_hsla(p.editor_bg))
        .text_color(color_to_hsla(p.editor_fg))
        .child(
            div()
                .px(px(4.0))
                .flex()
                .items_center()
                .gap(px(4.0))
                .child(toggle)
                .py(px(4.0))
                .bg(color_to_hsla(p.sidebar_bg))
                .child(app.t("agents.worktrees").to_string()),
        )
        .child(list)
}
