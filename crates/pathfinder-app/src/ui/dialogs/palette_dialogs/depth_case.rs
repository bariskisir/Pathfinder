use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, primary_btn, secondary_btn};
use gpui_kit::{AnyElement, Context, IntoElement, ParentElement, Styled, div, px};
use pathfinder_core::PathFinderPalette;

pub(super) fn render_set_depth(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let muted = color_to_hsla(p.muted_fg);

    (
        t("dialog.set_depth_title"),
        440.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(modal_field(t("field.remote"), &app.modal_input_1, muted))
            .child(modal_field(
                t("field.shallow_depth"),
                &app.modal_input_2,
                muted,
            ))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .child(secondary_btn(
                        "depth-unshallow",
                        t("dialog.unshallow_btn"),
                        p,
                        cx,
                        Box::new(|a, _, cx| {
                            let rem = a.modal_input_1.read(cx).value().trim().to_string();
                            let remote = (!rem.is_empty()).then_some(rem);
                            a.modal = ActiveModal::None;
                            a.fetch_set_depth_async(remote, None, cx);
                        }),
                    ))
                    .child(
                        div()
                            .flex()
                            .gap(px(8.0))
                            .child(secondary_btn(
                                "depth-cancel",
                                t("common.cancel"),
                                p,
                                cx,
                                Box::new(|a, _, cx| {
                                    a.modal = ActiveModal::None;
                                    cx.notify();
                                }),
                            ))
                            .child(primary_btn(
                                "depth-apply",
                                t("common.apply"),
                                p,
                                cx,
                                Box::new(|a, _, cx| {
                                    let rem = a.modal_input_1.read(cx).value().trim().to_string();
                                    let depth_raw =
                                        a.modal_input_2.read(cx).value().trim().to_string();
                                    let Ok(depth) = depth_raw.parse::<u32>() else {
                                        let msg = a.t("toast.invalid_depth").to_string();
                                        a.notify_toast(ToastKind::Warning, msg, cx);
                                        return;
                                    };
                                    let remote = (!rem.is_empty()).then_some(rem);
                                    a.modal = ActiveModal::None;
                                    a.fetch_set_depth_async(remote, Some(depth), cx);
                                }),
                            )),
                    ),
            )
            .into_any_element(),
    )
}

pub(super) fn render_fix_case(
    app: &PathFinderApp,
    old_path: &str,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let muted = color_to_hsla(p.muted_fg);
    let old = old_path.to_string();

    (
        t("dialog.fix_case_title"),
        460.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(div().text_xs().text_color(muted).child(old.clone()))
            .child(modal_field(
                t("field.new_file_path"),
                &app.modal_input_1,
                muted,
            ))
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(secondary_btn(
                        "fixcase-cancel",
                        t("common.cancel"),
                        p,
                        cx,
                        Box::new(|a, _, cx| {
                            a.modal = ActiveModal::None;
                            cx.notify();
                        }),
                    ))
                    .child(primary_btn(
                        "fixcase-ok",
                        t("common.apply"),
                        p,
                        cx,
                        Box::new(move |a, _, cx| {
                            let next = a.modal_input_1.read(cx).value().trim().to_string();
                            a.modal = ActiveModal::None;
                            a.fix_case_change_async(old.clone(), next, cx);
                        }),
                    )),
            )
            .into_any_element(),
    )
}
