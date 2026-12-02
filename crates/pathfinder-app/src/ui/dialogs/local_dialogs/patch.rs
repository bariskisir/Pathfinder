use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, modal_path_field, primary_btn, secondary_btn};
use gpui_kit::{Context, IntoElement, ParentElement, Styled, div, px};
use pathfinder_core::PathFinderPalette;
use std::path::PathBuf;

pub(super) fn render_patch_dialog(
    app: &mut PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let muted = color_to_hsla(p.muted_fg);

    (
        t("dialog.patch_title"),
        520.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(modal_path_field(
                t("field.patch_path"),
                &app.modal_input_1,
                "patch-browse-file",
                t("common.browse"),
                p,
                cx,
                Box::new(|a, w, cx| {
                    let inp = a.modal_input_1.clone();
                    a.pick_save_file_into_input(
                        inp,
                        "field.patch_path",
                        Some("changes.patch".into()),
                        w,
                        cx,
                    );
                }),
            ))
            .child(modal_field(
                t("field.patch_revspec"),
                &app.modal_input_2,
                muted,
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .justify_end()
                    .gap(px(6.0))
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
                        "p-exp",
                        t("patch.export_diff"),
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
                            let busy = a.t("busy.exporting_patch").to_string();
                            let ok = a.t("toast.exported_patch").to_string();
                            a.modal = ActiveModal::None;
                            a.run_async_git_op(
                                busy,
                                ok,
                                move |repo| repo.export_patch(false, &path),
                                cx,
                            );
                        }),
                    ))
                    .child(secondary_btn(
                        "p-fmt",
                        t("patch.format_patch"),
                        p,
                        cx,
                        Box::new(|a, _, cx| {
                            let raw = a.modal_input_1.read(cx).value().trim().to_string();
                            let rev = a.modal_input_2.read(cx).value().trim().to_string();
                            if raw.is_empty() || rev.is_empty() {
                                let msg = a.t("toast.fields_required").to_string();
                                a.notify_toast(ToastKind::Warning, msg, cx);
                                return;
                            }
                            let dir = PathBuf::from(raw);
                            let busy = a.t("busy.formatting_patch").to_string();
                            let ok = a.t("toast.formatted_patch").to_string();
                            a.modal = ActiveModal::None;
                            a.run_async_git_op(
                                busy,
                                ok,
                                move |repo| repo.format_patch(&rev, &dir).map(|_| ()),
                                cx,
                            );
                        }),
                    ))
                    .child(secondary_btn(
                        "p-am",
                        t("patch.apply_mailbox"),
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
                            let busy = a.t("busy.applying_mailbox").to_string();
                            let ok = a.t("toast.applied_mailbox").to_string();
                            a.modal = ActiveModal::None;
                            a.run_async_git_op(busy, ok, move |repo| repo.apply_mailbox(&path), cx);
                        }),
                    ))
                    .child(primary_btn(
                        "p-app",
                        t("patch.apply_patch"),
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
                            let busy = a.t("busy.applying_patch").to_string();
                            let ok = a.t("toast.applied_patch").to_string();
                            a.modal = ActiveModal::None;
                            a.run_async_git_op(
                                busy,
                                ok,
                                move |repo| repo.apply_patch_file(&path, false),
                                cx,
                            );
                        }),
                    )),
            )
            .into_any_element(),
    )
}
