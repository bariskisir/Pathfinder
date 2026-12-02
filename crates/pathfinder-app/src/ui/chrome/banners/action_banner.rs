use super::action_buttons::render_operation_actions;
use crate::state::{ActiveModal, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    Window, div, px,
};
use pathfinder_git::RepoOperationState;

/// Top critical workflow banner (only shown for Missing Git or an active
/// in-progress Merge / Rebase / Cherry-Pick / Revert / Bisect state).
pub fn render_action_banner(
    app: &mut PathFinderApp,
    _window: &mut Window,
    cx: &mut Context<PathFinderApp>,
) -> Option<impl IntoElement + use<>> {
    let p = app.palette.clone();

    if !app.git_installation.is_available() {
        let title = app.t("git_missing.title").to_string();
        let recheck = app.t("common.recheck").to_string();
        return Some(
            div()
                .w_full()
                .px(px(10.0))
                .py(px(5.0))
                .flex()
                .items_center()
                .justify_between()
                .bg(color_to_hsla(p.status_bar_warning_bg))
                .text_color(color_to_hsla(p.status_bar_warning_fg))
                .text_xs()
                .child(format!("⚠ {title}"))
                .child(
                    div()
                        .id("banner-git-setup")
                        .px(px(8.0))
                        .py(px(2.0))
                        .rounded(px(3.0))
                        .bg(color_to_hsla(p.editor_bg))
                        .text_color(color_to_hsla(p.editor_fg))
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.modal = ActiveModal::GitMissing;
                            cx.notify();
                        }))
                        .child(recheck),
                ),
        );
    }

    let op = app
        .active_tab()
        .map(|t| t.status.operation.clone())
        .unwrap_or_default();
    let conflicts = app
        .active_tab()
        .map(|t| t.status.conflict_count())
        .unwrap_or(0);

    if op.is_in_progress() {
        let warn_bg = color_to_hsla(p.status_bar_warning_bg);
        let warn_fg = color_to_hsla(p.status_bar_warning_fg);
        let label = op.banner_label().unwrap_or_default();
        let is_rebase = matches!(op, RepoOperationState::Rebasing { .. });
        let is_bisect = matches!(op, RepoOperationState::Bisecting);
        let conflict_suffix = if conflicts > 0 {
            let cnt = conflicts.to_string();
            format!(
                " — {}",
                app.tf("banner.unresolved_conflicts", &[("count", &cnt)])
            )
        } else {
            String::new()
        };

        let bar = div()
            .w_full()
            .px(px(10.0))
            .py(px(5.0))
            .flex()
            .items_center()
            .justify_between()
            .bg(warn_bg)
            .text_color(warn_fg)
            .text_xs()
            .child(
                div()
                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                    .child(format!("⚠ {label}{conflict_suffix}")),
            )
            .child(render_operation_actions(
                app, &p, conflicts, is_rebase, is_bisect, cx,
            ));

        return Some(bar);
    }

    None
}
