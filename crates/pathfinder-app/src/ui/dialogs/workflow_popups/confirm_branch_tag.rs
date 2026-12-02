use crate::state::{ActiveModal, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{danger_btn, secondary_btn};
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, prelude::FluentBuilder as _, px,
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

    let name_del = name.clone();
    let name_tog = name.clone();
    let prompt = if is_remote {
        cat.tf("confirm.delete_remote_branch", &[("name", &name)])
    } else {
        cat.tf("confirm.delete_local_branch", &[("name", &name)])
    };

    (
        t("dialog.delete_branch_title"),
        440.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(div().text_xs().text_color(fg).child(prompt))
            .when(!is_remote, |el| {
                el.child(
                    div()
                        .id("del-br-force")
                        .cursor_pointer()
                        .text_xs()
                        .text_color(fg)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.modal = ActiveModal::DeleteBranchConfirm {
                                name: name_tog.clone(),
                                is_remote: false,
                                force: !force,
                            };
                            cx.notify();
                        }))
                        .child(format!(
                            "{} {}",
                            if force { "☑" } else { "☐" },
                            t("confirm.force_delete_branch")
                        )),
                )
            })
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
                        "m-delbr-ok",
                        t("common.delete"),
                        p,
                        cx,
                        Box::new(move |a, _, cx| {
                            a.modal = ActiveModal::None;
                            if is_remote {
                                a.delete_remote_branch(&name_del, cx);
                            } else {
                                a.delete_branch(&name_del, force, cx);
                            }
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
        420.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(
                div()
                    .text_xs()
                    .text_color(fg)
                    .child(cat.tf("confirm.delete_tag", &[("name", &name)])),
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
                        "m-deltag-ok",
                        t("common.delete"),
                        p,
                        cx,
                        Box::new(move |a, _, cx| {
                            a.modal = ActiveModal::None;
                            a.delete_tag(&name_del, cx);
                        }),
                    )),
            )
            .into_any_element(),
    )
}
