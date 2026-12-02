use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{danger_btn, modal_field, primary_btn, secondary_btn};
use gpui_kit::{Context, IntoElement, ParentElement, Styled, div, px};
use pathfinder_core::PathFinderPalette;

pub(super) fn render_drop_stash(
    app: &mut PathFinderApp,
    selector: String,
    message: String,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let btn_bg = color_to_hsla(p.sidebar_bg);
    let sel_drop = selector.clone();

    (
        t("dialog.drop_stash_title"),
        440.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(
                div()
                    .text_xs()
                    .text_color(fg)
                    .child(cat.tf("confirm.drop_stash", &[("selector", &selector)])),
            )
            .child(
                div()
                    .p(px(8.0))
                    .rounded(px(4.0))
                    .bg(btn_bg)
                    .text_xs()
                    .text_color(muted)
                    .child(message),
            )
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
                        "m-dropst-ok",
                        t("dialog.drop_stash_title"),
                        p,
                        cx,
                        Box::new(move |a, _, cx| {
                            a.modal = ActiveModal::None;
                            a.drop_stash(&sel_drop, cx);
                        }),
                    )),
            )
            .into_any_element(),
    )
}

pub(super) fn render_stash_branch(
    app: &mut PathFinderApp,
    selector: String,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let muted = color_to_hsla(p.muted_fg);
    let sel_run = selector.clone();

    (
        t("dialog.stash_branch_title"),
        440.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(
                div()
                    .text_xs()
                    .text_color(muted)
                    .child(cat.tf("stash_branch.prompt", &[("selector", &selector)])),
            )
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
                        "m-stbr-ok",
                        t("branch.create_btn"),
                        p,
                        cx,
                        Box::new(move |a, _, cx| {
                            let name = a.modal_input_1.read(cx).value().trim().to_string();
                            if name.is_empty() {
                                let msg = a.t("toast.fields_required").to_string();
                                a.notify_toast(ToastKind::Warning, msg, cx);
                                return;
                            }
                            a.modal = ActiveModal::None;
                            a.branch_from_stash(&name, &sel_run, cx);
                        }),
                    )),
            )
            .into_any_element(),
    )
}
