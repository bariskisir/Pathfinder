use crate::state::{PathFinderApp, ToastKind};
use crate::theme_bridge::color_to_hsla;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, prelude::FluentBuilder as _, px,
};
use pathfinder_core::PathFinderPalette;

pub(super) fn render_operation_actions(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    conflicts: usize,
    is_rebase: bool,
    is_bisect: bool,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let resolve_lbl = app.t("banner.open_conflict_solver").to_string();
    let good_lbl = app.t("banner.bisect_good").to_string();
    let bad_lbl = app.t("banner.bisect_bad").to_string();
    let continue_lbl = app.t("banner.continue").to_string();
    let step_lbl = app.t("banner.step").to_string();
    let skip_lbl = app.t("banner.skip").to_string();
    let abort_lbl = if is_bisect {
        app.t("banner.reset_bisect").to_string()
    } else {
        app.t("banner.abort").to_string()
    };

    let mut actions = div().flex().items_center().gap(px(6.0));
    if conflicts > 0 {
        actions = actions.child(
            div()
                .id("banner-resolve")
                .px(px(8.0))
                .py(px(2.0))
                .rounded(px(3.0))
                .bg(color_to_hsla(p.accent_blue))
                .text_color(color_to_hsla(p.accent_blue_fg))
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| this.open_conflict_solver(None, cx)))
                .child(resolve_lbl),
        );
    }

    if is_bisect {
        actions = actions
            .child(
                div()
                    .id("banner-bisect-good")
                    .px(px(8.0))
                    .py(px(2.0))
                    .rounded(px(3.0))
                    .bg(color_to_hsla(p.git_added))
                    .text_color(color_to_hsla(p.editor_bg))
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        let busy = this.t("busy.bisect_good").to_string();
                        this.run_async_git_op_message(
                            busy,
                            ToastKind::Info,
                            |repo| repo.bisect_good(None).map(|s| s.message),
                            cx,
                        );
                    }))
                    .child(good_lbl),
            )
            .child(
                div()
                    .id("banner-bisect-bad")
                    .px(px(8.0))
                    .py(px(2.0))
                    .rounded(px(3.0))
                    .bg(color_to_hsla(p.error_fg))
                    .text_color(color_to_hsla(p.accent_blue_fg))
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        let busy = this.t("busy.bisect_bad").to_string();
                        this.run_async_git_op_message(
                            busy,
                            ToastKind::Info,
                            |repo| repo.bisect_bad(None).map(|s| s.message),
                            cx,
                        );
                    }))
                    .child(bad_lbl),
            );
    } else {
        actions = actions
            .child(
                div()
                    .id("banner-continue")
                    .px(px(8.0))
                    .py(px(2.0))
                    .rounded(px(3.0))
                    .bg(color_to_hsla(p.editor_bg))
                    .text_color(color_to_hsla(p.editor_fg))
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| this.continue_in_progress_op(cx)))
                    .child(continue_lbl),
            )
            .when(is_rebase, |el| {
                el.child(
                    div()
                        .id("banner-step")
                        .px(px(8.0))
                        .py(px(2.0))
                        .rounded(px(3.0))
                        .bg(color_to_hsla(p.editor_bg))
                        .text_color(color_to_hsla(p.editor_fg))
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| this.rebase_step_async(cx)))
                        .child(step_lbl),
                )
                .child(
                    div()
                        .id("banner-skip")
                        .px(px(8.0))
                        .py(px(2.0))
                        .rounded(px(3.0))
                        .bg(color_to_hsla(p.editor_bg))
                        .text_color(color_to_hsla(p.editor_fg))
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| this.skip_rebase_step(cx)))
                        .child(skip_lbl),
                )
            });
    }

    actions.child(
        div()
            .id("banner-abort")
            .px(px(8.0))
            .py(px(2.0))
            .rounded(px(3.0))
            .bg(color_to_hsla(p.error_fg))
            .text_color(color_to_hsla(p.accent_blue_fg))
            .cursor_pointer()
            .on_click(cx.listener(|this, _, _, cx| this.request_abort_in_progress_op(cx)))
            .child(abort_lbl),
    )
}
