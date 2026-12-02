use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{danger_btn, modal_path_field, primary_btn, secondary_btn};
use gpui_kit::{Context, IntoElement, ParentElement, Styled, div, px};
use pathfinder_core::PathFinderPalette;
use std::path::PathBuf;

pub(super) fn render_save_commit_file_as(
    app: &mut PathFinderApp,
    hash: String,
    path: String,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let h = hash.clone();
    let rel = path.clone();

    (
        cat.tf("dialog.save_file_as_title", &[("path", &path)]),
        480.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(modal_path_field(
                t("field.dest_file_path"),
                &app.modal_input_1,
                "save-as-browse-file",
                t("common.browse"),
                p,
                cx,
                Box::new(|a, w, cx| {
                    let inp = a.modal_input_1.clone();
                    let def_name = std::path::Path::new(inp.read(cx).value().as_ref())
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned());
                    a.pick_save_file_into_input(inp, "field.dest_file_path", def_name, w, cx);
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
                        "m-save-as-ok",
                        t("common.save"),
                        p,
                        cx,
                        Box::new(move |a, _, cx| {
                            let raw = a.modal_input_1.read(cx).value().trim().to_string();
                            if raw.is_empty() {
                                let msg = a.t("toast.fields_required").to_string();
                                a.notify_toast(ToastKind::Warning, msg, cx);
                                return;
                            }
                            a.save_file_at_commit_async(
                                h.clone(),
                                rel.clone(),
                                PathBuf::from(raw),
                                cx,
                            );
                        }),
                    )),
            )
            .into_any_element(),
    )
}

pub(super) fn render_delete_remote_tag_confirm(
    app: &mut PathFinderApp,
    remote: String,
    name: String,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let r = remote.clone();
    let n = name.clone();

    (
        t("dialog.delete_remote_tag_title"),
        440.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(div().text_xs().text_color(fg).child(cat.tf(
                "confirm.delete_remote_tag",
                &[("name", &name), ("remote", &remote)],
            )))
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
                    .child(danger_btn(
                        "m-del-rtag-ok",
                        t("common.delete"),
                        p,
                        cx,
                        Box::new(move |a, _, cx| {
                            a.modal = ActiveModal::None;
                            a.delete_remote_tag(&r, &n, cx);
                        }),
                    )),
            )
            .into_any_element(),
    )
}
