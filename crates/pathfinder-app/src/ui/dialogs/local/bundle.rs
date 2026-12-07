use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, modal_path_field, primary_btn, secondary_btn};
use gpui_kit::{Context, IntoElement, ParentElement, Styled, div, px};
use pathfinder_core::PathFinderPalette;
use std::path::PathBuf;

pub(super) fn render_bundle_dialog(
    app: &mut PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let muted = color_to_hsla(p.muted_fg);

    (
        t("dialog.bundle_title"),
        480.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(modal_path_field(
                t("field.bundle_path"),
                &app.modal_input_1,
                "bundle-browse-file",
                t("common.browse"),
                p,
                cx,
                Box::new(|a, w, cx| {
                    let inp = a.modal_input_1.clone();
                    a.pick_save_file_into_input(
                        inp,
                        "field.bundle_path",
                        Some("repo.bundle".into()),
                        w,
                        cx,
                    );
                }),
            ))
            .child(modal_field(
                t("field.bundle_refs"),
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
                        "bnd-verify",
                        t("bundle.verify_btn"),
                        p,
                        cx,
                        Box::new(|a, _, cx| {
                            let raw = a.modal_input_1.read(cx).value().trim().to_string();
                            if raw.is_empty() {
                                let msg = a.t("toast.fields_required").to_string();
                                a.notify_toast(ToastKind::Warning, msg, cx);
                                return;
                            }
                            let path = PathBuf::from(raw);
                            let busy = a.t("busy.verifying_bundle").to_string();
                            a.modal = ActiveModal::None;
                            a.run_async_git_op_message(
                                busy,
                                ToastKind::Success,
                                move |repo| repo.verify_bundle(&path),
                                cx,
                            );
                        }),
                    ))
                    .child(primary_btn(
                        "bnd-create",
                        t("bundle.create_btn"),
                        p,
                        cx,
                        Box::new(|a, _, cx| {
                            let raw = a.modal_input_1.read(cx).value().trim().to_string();
                            let refs = a.modal_input_2.read(cx).value().trim().to_string();
                            if raw.is_empty() || refs.is_empty() {
                                let msg = a.t("toast.fields_required").to_string();
                                a.notify_toast(ToastKind::Warning, msg, cx);
                                return;
                            }
                            let path = PathBuf::from(raw);
                            let busy = a.t("busy.creating_bundle").to_string();
                            let ok = a.t("toast.created_bundle").to_string();
                            a.modal = ActiveModal::None;
                            a.run_async_git_op(
                                busy,
                                ok,
                                move |repo| {
                                    let tokens: Vec<&str> = refs.split_whitespace().collect();
                                    repo.create_bundle(&path, &tokens)
                                },
                                cx,
                            );
                        }),
                    )),
            )
            .into_any_element(),
    )
}
