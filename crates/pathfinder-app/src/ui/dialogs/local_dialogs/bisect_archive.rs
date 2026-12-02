use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, modal_path_field, primary_btn, secondary_btn};
use gpui_kit::{Context, IntoElement, ParentElement, Styled, div, px};
use pathfinder_core::PathFinderPalette;
use std::path::PathBuf;

pub(super) fn render_create_archive(
    app: &mut PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let muted = color_to_hsla(p.muted_fg);

    (
        t("dialog.archive_title"),
        460.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(modal_field(
                t("field.target_ref"),
                &app.modal_input_1,
                muted,
            ))
            .child(modal_path_field(
                t("field.archive_output"),
                &app.modal_input_2,
                "archive-browse-file",
                t("common.browse"),
                p,
                cx,
                Box::new(|a, w, cx| {
                    let inp = a.modal_input_2.clone();
                    a.pick_save_file_into_input(
                        inp,
                        "field.archive_output",
                        Some("archive.zip".into()),
                        w,
                        cx,
                    );
                }),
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
                        "arc-ok",
                        t("archive.create_btn"),
                        p,
                        cx,
                        Box::new(|a, _, cx| {
                            let r = a.modal_input_1.read(cx).value().trim().to_string();
                            let out_raw = a.modal_input_2.read(cx).value().trim().to_string();
                            if r.is_empty() || out_raw.is_empty() {
                                let msg = a.t("toast.fields_required").to_string();
                                a.notify_toast(ToastKind::Warning, msg, cx);
                                return;
                            }
                            let out = PathBuf::from(out_raw);
                            let busy = a.t("busy.creating_archive").to_string();
                            let ok = a.t("toast.created_archive").to_string();
                            a.modal = ActiveModal::None;
                            a.run_async_git_op(
                                busy,
                                ok,
                                move |repo| repo.create_archive(&r, &out),
                                cx,
                            );
                        }),
                    )),
            )
            .into_any_element(),
    )
}

pub(super) fn render_bisect_dialog(
    app: &mut PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let muted = color_to_hsla(p.muted_fg);

    (
        t("dialog.bisect_title"),
        460.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(modal_field(t("field.bad_ref"), &app.modal_input_1, muted))
            .child(modal_field(t("field.good_ref"), &app.modal_input_2, muted))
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
                        "bs-start",
                        t("bisect.start_btn"),
                        p,
                        cx,
                        Box::new(|a, _, cx| {
                            let bad = a.modal_input_1.read(cx).value().trim().to_string();
                            let good = a.modal_input_2.read(cx).value().trim().to_string();
                            if bad.is_empty() || good.is_empty() {
                                let msg = a.t("toast.fields_required").to_string();
                                a.notify_toast(ToastKind::Warning, msg, cx);
                                return;
                            }
                            let busy = a.t("busy.starting_bisect").to_string();
                            a.modal = ActiveModal::None;
                            a.run_async_git_op_message(
                                busy,
                                ToastKind::Info,
                                move |repo| repo.bisect_start(&bad, &good).map(|s| s.message),
                                cx,
                            );
                        }),
                    )),
            )
            .into_any_element(),
    )
}
