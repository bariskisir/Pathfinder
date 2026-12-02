use crate::state::{ActiveModal, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, primary_btn, secondary_btn};
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, px,
};
use pathfinder_core::PathFinderPalette;

pub(super) fn render_push_up_to_commit(
    app: &mut PathFinderApp,
    hash: String,
    short_hash: String,
    force_with_lease: bool,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);

    let h_tog = hash.clone();
    let sh_tog = short_hash.clone();
    let h_ok = hash.clone();
    (
        cat.tf("dialog.push_upto_title", &[("hash", &short_hash)]),
        460.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(modal_field(
                t("field.remote_name"),
                &app.modal_input_1,
                muted,
            ))
            .child(modal_field(
                t("field.branch_name"),
                &app.modal_input_2,
                muted,
            ))
            .child(
                div()
                    .id("put-fwl")
                    .cursor_pointer()
                    .text_xs()
                    .text_color(fg)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.modal = ActiveModal::PushUpToCommit {
                            hash: h_tog.clone(),
                            short_hash: sh_tog.clone(),
                            force_with_lease: !force_with_lease,
                        };
                        cx.notify();
                    }))
                    .child(format!(
                        "{} --force-with-lease",
                        if force_with_lease { "☑" } else { "☐" }
                    )),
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
                    .child(primary_btn(
                        "m-push-upto-ok",
                        t("toolbar.push"),
                        p,
                        cx,
                        Box::new(move |a, _, cx| {
                            let rem = a.modal_input_1.read(cx).value().to_string();
                            let br = a.modal_input_2.read(cx).value().to_string();
                            a.push_up_to_commit_async(rem, h_ok.clone(), br, force_with_lease, cx);
                        }),
                    )),
            )
            .into_any_element(),
    )
}
