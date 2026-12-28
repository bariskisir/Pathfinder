use crate::foundation::PathFinderPalette;
use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, secondary_btn};
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder as _, px,
};

pub(super) fn render_create_tag(
    app: &mut PathFinderApp,
    target: Option<String>,
    annotated: bool,
    gpg_sign: bool,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);

    let enabled = !app.modal_input_1.read(cx).value().trim().is_empty();
    let submit = move |push: bool| -> crate::ui::widgets::AppActionFn {
        Box::new(move |a, _, cx| {
            let name = a.modal_input_1.read(cx).value().trim().to_string();
            if name.is_empty() {
                let msg = a.t("toast.fields_required").to_string();
                a.notify_toast(ToastKind::Warning, msg, cx);
                return;
            }
            let msg = a.modal_input_2.read(cx).value().to_string();
            let tgt = a.modal_input_3.read(cx).value().trim().to_string();
            let tgt_opt = (!tgt.is_empty()).then_some(tgt);
            let msg_opt = (annotated && !msg.trim().is_empty()).then_some(msg);
            let busy = a.tf("busy.creating_tag", &[("name", &name)]);
            let ok = a.tf("toast.created_tag", &[("name", &name)]);
            a.modal = ActiveModal::None;
            let created = name.clone();
            a.run_async_git_op_with_callback(
                busy,
                ok,
                move |repo| repo.create_tag_with_sign(&name, tgt_opt.as_deref(), msg_opt.as_deref(), gpg_sign),
                Some(Box::new(move |app, cx| {
                    if push {
                        app.push_tag_to_origin(&created, cx);
                    }
                })),
                cx,
            );
        })
    };
    (
        t("dialog.add_tag_title"),
        520.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(modal_field(t("field.tag_name"), &app.modal_input_1, muted))
            .child(modal_field(t("field.tag_message"), &app.modal_input_2, muted))
            .child(modal_field(t("field.target_ref"), &app.modal_input_3, muted))
            .child(
                div()
                    .id("tag-gpg")
                    .cursor_pointer()
                    .text_xs()
                    .text_color(fg)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.modal =
                            ActiveModal::CreateTag { target: target.clone(), annotated, gpg_sign: !gpg_sign };
                        cx.notify();
                    }))
                    .child(format!("{} {}", if gpg_sign { "☑" } else { "☐" }, t("tag.gpg_sign"))),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .justify_end()
                    .gap(px(8.0))
                    .child(super::create_button(
                        "m-tag-ok",
                        t("tag.create_btn"),
                        true,
                        enabled,
                        p,
                        cx,
                        submit(false),
                    ))
                    .when(app.default_remote().is_some(), |el| {
                        el.child(super::create_button(
                            "m-tag-push",
                            t("tag.create_push"),
                            false,
                            enabled,
                            p,
                            cx,
                            submit(true),
                        ))
                    })
                    .child(secondary_btn(
                        "m-cancel",
                        t("common.cancel"),
                        p,
                        cx,
                        Box::new(|a, _, cx| a.close_inspector_modal(cx)),
                    )),
            )
            .into_any_element(),
    )
}
