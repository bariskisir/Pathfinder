//! Exit confirmation modal shown when closing the last Pathfinder window.

use super::confirm_ops::question_circle_badge;
use crate::state::{ActiveModal, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{primary_btn, secondary_btn};
use gpui_kit::{
    AnyElement, Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::PathFinderPalette;

pub(super) fn render_exit_confirm(
    app: &mut PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let dont_show = app.exit_confirm_dont_show;

    (
        t("dialog.exit_title"),
        450.0,
        div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(14.0))
                    .child(question_circle_badge(p))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.0))
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(fg)
                                    .child(t("confirm.exit_heading")),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(muted)
                                    .child(t("confirm.exit_summary")),
                            )
                            .child(
                                div()
                                    .h(px(2.0))
                                    .w_full()
                                    .mt(px(4.0))
                                    .rounded(px(1.0))
                                    .bg(border),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .child(
                        div()
                            .id("exit-confirm-dont-show")
                            .debug_selector(|| "exit-confirm-dont-show".to_string())
                            .cursor_pointer()
                            .text_xs()
                            .text_color(fg)
                            .on_click(cx.listener(|a, _, _, cx| {
                                a.exit_confirm_dont_show = !a.exit_confirm_dont_show;
                                cx.notify();
                            }))
                            .child(format!(
                                "{} {}",
                                if dont_show { "☑" } else { "☐" },
                                t("confirm.dont_show_again")
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(primary_btn(
                                "exit-confirm-ok",
                                t("confirm.exit_now"),
                                p,
                                cx,
                                Box::new(|a, w, cx| {
                                    a.confirm_and_quit_app(w, cx);
                                }),
                            ))
                            .child(secondary_btn(
                                "m-cancel",
                                t("common.cancel"),
                                p,
                                cx,
                                Box::new(|a, _, cx| {
                                    a.modal = ActiveModal::None;
                                    cx.notify();
                                }),
                            )),
                    ),
            )
            .into_any_element(),
    )
}
