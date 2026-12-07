use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, primary_btn, secondary_btn};
use gpui_kit::{Context, IntoElement, ParentElement, Styled, div, px};
use pathfinder_core::PathFinderPalette;

pub(super) fn render_checkout_ref(
    app: &mut PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let muted = color_to_hsla(p.muted_fg);

    (
        t("dialog.checkout_ref_title"),
        440.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(modal_field(
                t("field.target_ref"),
                &app.modal_input_1,
                muted,
            ))
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(secondary_btn(
                        "m-cancel",
                        t("common.cancel"),
                        p,
                        cx,
                        Box::new(|a, _, cx| {
                            a.modal = ActiveModal::None;
                            cx.notify();
                        }),
                    ))
                    .child(primary_btn(
                        "m-co-ok",
                        t("common.checkout"),
                        p,
                        cx,
                        Box::new(|a, _, cx| {
                            let target = a.modal_input_1.read(cx).value().trim().to_string();
                            if target.is_empty() {
                                let msg = a.t("toast.fields_required").to_string();
                                a.notify_toast(ToastKind::Warning, msg, cx);
                                return;
                            }
                            a.modal = ActiveModal::None;
                            a.checkout_ref(&target, cx);
                        }),
                    )),
            )
            .into_any_element(),
    )
}

pub(super) fn render_set_upstream(
    app: &mut PathFinderApp,
    branch: String,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let muted = color_to_hsla(p.muted_fg);

    (
        cat.tf("dialog.set_upstream_title", &[("branch", &branch)]),
        440.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(modal_field(
                t("field.upstream_branch"),
                &app.modal_input_1,
                muted,
            ))
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(secondary_btn(
                        "m-cancel",
                        t("common.cancel"),
                        p,
                        cx,
                        Box::new(|a, _, cx| {
                            a.modal = ActiveModal::None;
                            cx.notify();
                        }),
                    ))
                    .child(primary_btn(
                        "m-up-ok",
                        t("branch.set_upstream_btn"),
                        p,
                        cx,
                        Box::new(move |a, _, cx| {
                            let up = a.modal_input_1.read(cx).value().trim().to_string();
                            if up.is_empty() {
                                let msg = a.t("toast.fields_required").to_string();
                                a.notify_toast(ToastKind::Warning, msg, cx);
                                return;
                            }
                            let br = branch.clone();
                            let busy = a.t("busy.updating_upstream").to_string();
                            let ok = a.t("toast.updated_upstream").to_string();
                            a.modal = ActiveModal::None;
                            a.run_async_git_op(
                                busy,
                                ok,
                                move |repo| repo.set_upstream(&br, &up),
                                cx,
                            );
                        }),
                    )),
            )
            .into_any_element(),
    )
}
