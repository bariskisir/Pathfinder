use super::confirm_ops::warning_triangle_badge;
use crate::state::{ActiveModal, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{danger_btn, secondary_btn};
use gpui_kit::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::PathFinderPalette;

pub(super) fn render_delete_branch(
    app: &mut PathFinderApp,
    name: String,
    is_remote: bool,
    force: bool,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);

    let name_del = name.clone();
    let name_tog = name.clone();
    let heading = cat.tf("confirm.delete_branch_heading", &[("name", &name)]);
    let remote_name = name
        .split_once('/')
        .map(|(r, _)| r.to_string())
        .unwrap_or_else(|| "origin".to_string());
    let hint = if is_remote {
        t("confirm.delete_remote_branch_hint")
    } else {
        cat.tf("confirm.delete_local_branch", &[("name", &name)])
    };
    let checkbox_label = if is_remote {
        cat.tf(
            "confirm.delete_from_remote_repo",
            &[("remote", &remote_name)],
        )
    } else {
        t("confirm.force_delete_branch")
    };

    (
        t("dialog.delete_branch_title"),
        490.0,
        div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(14.0))
                    .child(warning_triangle_badge(p))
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
                                    .child(heading),
                            )
                            .child(div().text_xs().text_color(muted).child(hint))
                            .child(div().h(px(1.0)).w_full().mt(px(4.0)).bg(border))
                            .child(
                                div()
                                    .id("del-br-force")
                                    .debug_selector(|| "del-br-force".to_string())
                                    .pt(px(2.0))
                                    .cursor_pointer()
                                    .text_xs()
                                    .text_color(fg)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.modal = ActiveModal::DeleteBranchConfirm {
                                            name: name_tog.clone(),
                                            is_remote,
                                            force: !force,
                                        };
                                        cx.notify();
                                    }))
                                    .child(format!(
                                        "{} {checkbox_label}",
                                        if force { "☑" } else { "☐" }
                                    )),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(danger_btn(
                        "m-delbr-ok",
                        t("common.delete"),
                        p,
                        cx,
                        Box::new(move |a, _, cx| {
                            a.modal = ActiveModal::None;
                            if is_remote {
                                if force {
                                    a.delete_remote_branch(&name_del, cx);
                                } else {
                                    a.delete_remote_tracking_ref(&name_del, cx);
                                }
                            } else {
                                a.delete_branch(&name_del, force, cx);
                            }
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
            )
            .into_any_element(),
    )
}

pub(super) fn render_delete_tag(
    app: &mut PathFinderApp,
    name: String,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let name_del = name.clone();

    (
        t("dialog.delete_tag_title"),
        440.0,
        div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(14.0))
                    .child(warning_triangle_badge(p))
                    .child(
                        div()
                            .flex_1()
                            .text_sm()
                            .font_weight(FontWeight::BOLD)
                            .text_color(fg)
                            .child(cat.tf("confirm.delete_tag", &[("name", &name)])),
                    ),
            )
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(danger_btn(
                        "m-deltag-ok",
                        t("common.delete"),
                        p,
                        cx,
                        Box::new(move |a, _, cx| {
                            a.modal = ActiveModal::None;
                            a.delete_tag(&name_del, cx);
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
            )
            .into_any_element(),
    )
}
