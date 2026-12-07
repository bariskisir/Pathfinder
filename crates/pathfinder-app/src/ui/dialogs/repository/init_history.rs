use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, modal_path_field, primary_btn, secondary_btn};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::PathFinderPalette;
use std::path::PathBuf;

pub(super) fn render_init_repo(
    app: &mut PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let muted = color_to_hsla(p.muted_fg);

    (
        t("dialog.init_title"),
        500.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(modal_path_field(
                t("field.dir_path"),
                &app.modal_input_1,
                "init-browse-dir",
                t("common.browse"),
                p,
                cx,
                Box::new(|a, w, cx| {
                    let inp = a.modal_input_1.clone();
                    a.pick_folder_into_input(inp, "field.dir_path", false, w, cx);
                }),
            ))
            .child(modal_field(
                t("field.initial_branch"),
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
                        "m-init-ok",
                        t("common.init"),
                        p,
                        cx,
                        Box::new(|a, _, cx| {
                            let raw = a.modal_input_1.read(cx).value().trim().to_string();
                            if raw.is_empty() {
                                let msg = a.t("toast.fields_required").to_string();
                                a.notify_toast(ToastKind::Warning, msg, cx);
                                return;
                            }
                            let dest = PathBuf::from(raw);
                            let br = a.modal_input_2.read(cx).value().trim().to_string();
                            let br_opt = (!br.is_empty()).then_some(br);
                            a.init_repository_async(dest, br_opt, cx);
                        }),
                    )),
            )
            .into_any_element(),
    )
}

pub(super) fn render_rename_repo(
    app: &mut PathFinderApp,
    path: PathBuf,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let muted = color_to_hsla(p.muted_fg);

    (
        t("dialog.rename_repo_title"),
        440.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(modal_field(t("field.repo_name"), &app.modal_input_1, muted))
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
                        "m-rename-repo-ok",
                        t("common.rename"),
                        p,
                        cx,
                        Box::new(move |a, _, cx| {
                            let next = a.modal_input_1.read(cx).value().trim().to_string();
                            if next.is_empty() {
                                let msg = a.t("toast.fields_required").to_string();
                                a.notify_toast(ToastKind::Warning, msg, cx);
                                return;
                            }
                            if a.settings.rename_repo(&path, &next) {
                                a.persist_settings();
                            }
                            a.modal = ActiveModal::None;
                            cx.notify();
                        }),
                    )),
            )
            .into_any_element(),
    )
}

pub(super) fn render_commit_message_history(
    app: &mut PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let btn_bg = color_to_hsla(p.sidebar_bg);

    let msgs = app.settings.recent_commit_messages.clone();
    let mut mlist = div()
        .id("cmh-scroll")
        .max_h(px(280.0))
        .overflow_y_scrollbar()
        .flex()
        .flex_col()
        .gap(px(4.0));
    if msgs.is_empty() {
        mlist = mlist.child(
            div()
                .text_xs()
                .text_color(muted)
                .child(t("commit_history.empty")),
        );
    } else {
        for (i, msg) in msgs.into_iter().enumerate() {
            let msg_pick = msg.clone();
            mlist = mlist.child(
                div()
                    .id(SharedString::from(format!("cmh-{i}")))
                    .p(px(6.0))
                    .rounded(px(4.0))
                    .bg(btn_bg)
                    .border_1()
                    .border_color(border)
                    .cursor_pointer()
                    .text_xs()
                    .text_color(fg)
                    .on_click(cx.listener(move |this, _, w, cx| {
                        this.commit_message_input
                            .update(cx, |s, cx| s.set_value(msg_pick.clone(), w, cx));
                        this.modal = ActiveModal::None;
                        cx.notify();
                    }))
                    .child(msg),
            );
        }
    }
    (
        t("dialog.commit_history_title"),
        500.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(mlist)
            .child(div().flex().justify_end().child(secondary_btn(
                "m-cancel",
                t("common.close"),
                p,
                cx,
                Box::new(|a, _, cx| {
                    a.modal = ActiveModal::None;
                    cx.notify();
                }),
            )))
            .into_any_element(),
    )
}
