use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, primary_btn, secondary_btn};
use gpui_kit::{Context, IntoElement, ParentElement, Styled, div, px};
use pathfinder_core::PathFinderPalette;

pub(super) fn render_create_branch(
    app: &mut PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let muted = color_to_hsla(p.muted_fg);

    (
        t("dialog.add_branch_title"),
        460.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(modal_field(
                t("field.branch_name"),
                &app.modal_input_1,
                muted,
            ))
            .child(modal_field(
                t("field.start_point"),
                &app.modal_input_2,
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
                    .child(secondary_btn(
                        "m-br-only",
                        t("branch.create_only"),
                        p,
                        cx,
                        Box::new(|a, _, cx| {
                            let name = a.modal_input_1.read(cx).value().trim().to_string();
                            if name.is_empty() {
                                let msg = a.t("toast.fields_required").to_string();
                                a.notify_toast(ToastKind::Warning, msg, cx);
                                return;
                            }
                            let sp = a.modal_input_2.read(cx).value().trim().to_string();
                            let sp_opt = (!sp.is_empty()).then_some(sp);
                            let busy = a.tf("busy.creating_branch", &[("name", &name)]);
                            let ok = a.tf("toast.created_branch", &[("name", &name)]);
                            a.modal = ActiveModal::None;
                            a.run_async_git_op(
                                busy,
                                ok,
                                move |repo| repo.create_branch(&name, sp_opt.as_deref(), false),
                                cx,
                            );
                        }),
                    ))
                    .child(primary_btn(
                        "m-br-co",
                        t("branch.create_checkout"),
                        p,
                        cx,
                        Box::new(|a, _, cx| {
                            let name = a.modal_input_1.read(cx).value().trim().to_string();
                            if name.is_empty() {
                                let msg = a.t("toast.fields_required").to_string();
                                a.notify_toast(ToastKind::Warning, msg, cx);
                                return;
                            }
                            let sp = a.modal_input_2.read(cx).value().trim().to_string();
                            let sp_opt = (!sp.is_empty()).then_some(sp);
                            let busy = a.tf("busy.creating_branch", &[("name", &name)]);
                            let ok = a.tf("toast.created_checkout_branch", &[("name", &name)]);
                            a.modal = ActiveModal::None;
                            a.run_async_git_op(
                                busy,
                                ok,
                                move |repo| repo.create_branch(&name, sp_opt.as_deref(), true),
                                cx,
                            );
                        }),
                    )),
            )
            .into_any_element(),
    )
}

pub(super) fn render_rename_branch(
    app: &mut PathFinderApp,
    old_name: String,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let muted = color_to_hsla(p.muted_fg);

    (
        cat.tf("dialog.rename_branch_title", &[("name", &old_name)]),
        440.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(modal_field(
                t("field.new_branch_name"),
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
                        "m-rbr-ok",
                        t("common.rename"),
                        p,
                        cx,
                        Box::new(move |a, _, cx| {
                            let new_name = a.modal_input_1.read(cx).value().trim().to_string();
                            if new_name.is_empty() {
                                let msg = a.t("toast.fields_required").to_string();
                                a.notify_toast(ToastKind::Warning, msg, cx);
                                return;
                            }
                            let old = old_name.clone();
                            let busy = a.tf("busy.renaming_branch", &[("name", &old)]);
                            let ok = a.tf("toast.renamed_branch", &[("name", &new_name)]);
                            a.modal = ActiveModal::None;
                            a.run_async_git_op(
                                busy,
                                ok,
                                move |repo| repo.rename_branch(&old, &new_name),
                                cx,
                            );
                        }),
                    )),
            )
            .into_any_element(),
    )
}
