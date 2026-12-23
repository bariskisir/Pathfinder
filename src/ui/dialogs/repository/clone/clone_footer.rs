use crate::foundation::{Catalog, PathFinderPalette};
use crate::state::{ActiveModal, CloneStep, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{primary_btn, secondary_btn};
use gpui_kit::{Context, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder as _, px};

pub(super) fn render_clone_footer(
    step: CloneStep,
    cat: &Catalog,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let t = |k: &str| cat.t(k).to_string();
    let border = color_to_hsla(p.border);

    div()
        .flex()
        .items_center()
        .justify_between()
        .pt(px(6.0))
        .border_t_1()
        .border_color(border)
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
        .child(
            div()
                .flex()
                .gap(px(6.0))
                .when(step != CloneStep::Repository, |el| {
                    let prev = match step {
                        CloneStep::Selection => CloneStep::Repository,
                        CloneStep::LocalDirectory => CloneStep::Selection,
                        CloneStep::Repository => CloneStep::Repository,
                    };
                    el.child(secondary_btn(
                        "clone-back-btn",
                        t("clone.back_btn"),
                        p,
                        cx,
                        Box::new(move |a, w, cx| {
                            a.set_clone_wizard_step(prev, w, cx);
                        }),
                    ))
                })
                .when(step != CloneStep::LocalDirectory, |el| {
                    let next = match step {
                        CloneStep::Repository => CloneStep::Selection,
                        CloneStep::Selection => CloneStep::LocalDirectory,
                        CloneStep::LocalDirectory => CloneStep::LocalDirectory,
                    };
                    el.child(primary_btn(
                        "clone-next-btn",
                        t("clone.next_btn"),
                        p,
                        cx,
                        Box::new(move |a, w, cx| {
                            a.set_clone_wizard_step(next, w, cx);
                        }),
                    ))
                })
                .when(step == CloneStep::LocalDirectory, |el| {
                    el.child(primary_btn(
                        "m-clone-ok",
                        t("clone.finish_btn"),
                        p,
                        cx,
                        Box::new(|a, _, cx| {
                            a.finish_clone_wizard(cx);
                        }),
                    ))
                }),
        )
}
