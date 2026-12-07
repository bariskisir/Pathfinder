use crate::state::{ActiveModal, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, primary_btn, secondary_btn};
use gpui_kit::component::Sizable;
use gpui_kit::component::input::Textarea;
use gpui_kit::{Context, IntoElement, ParentElement, Styled, div, px};
use pathfinder_core::PathFinderPalette;

pub(super) fn render_edit_commit_message(
    app: &mut PathFinderApp,
    hash: String,
    short_hash: String,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let muted = color_to_hsla(p.muted_fg);

    (
        cat.tf("dialog.edit_commit_msg_title", &[("hash", &short_hash)]),
        540.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(
                div()
                    .text_xs()
                    .text_color(muted)
                    .child(t("history.edit_msg_hint")),
            )
            .child(
                div()
                    .h(px(170.0))
                    .child(Textarea::new(&app.code_editor_input).small().h_full()),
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
                        "m-edit-msg-ok",
                        t("common.save"),
                        p,
                        cx,
                        Box::new(move |a, _, cx| {
                            let msg = a.code_editor_input.read(cx).value().to_string();
                            a.edit_commit_message_async(hash.clone(), msg, cx);
                        }),
                    )),
            )
            .into_any_element(),
    )
}

pub(super) fn render_edit_commit_author(
    app: &mut PathFinderApp,
    hash: String,
    short_hash: String,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let muted = color_to_hsla(p.muted_fg);

    (
        cat.tf("dialog.edit_commit_author_title", &[("hash", &short_hash)]),
        460.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(modal_field(
                t("prefs.git_user_name"),
                &app.modal_input_1,
                muted,
            ))
            .child(modal_field(
                t("prefs.git_user_email"),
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
                    .child(primary_btn(
                        "m-edit-auth-ok",
                        t("common.save"),
                        p,
                        cx,
                        Box::new(move |a, _, cx| {
                            let name = a.modal_input_1.read(cx).value().to_string();
                            let email = a.modal_input_2.read(cx).value().to_string();
                            a.edit_commit_author_async(hash.clone(), name, email, cx);
                        }),
                    )),
            )
            .into_any_element(),
    )
}
