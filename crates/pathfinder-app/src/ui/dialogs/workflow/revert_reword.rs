use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, primary_btn, secondary_btn};
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, px,
};
use pathfinder_core::PathFinderPalette;

pub(super) fn render_revert(
    app: &mut PathFinderApp,
    hash: String,
    subject: String,
    no_commit: bool,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let btn_bg = color_to_hsla(p.sidebar_bg);

    let h1 = hash.clone();
    let s1 = subject.clone();
    let h_run = hash.clone();

    (
        t("dialog.revert_title"),
        460.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(
                div()
                    .p(px(8.0))
                    .rounded(px(4.0))
                    .bg(btn_bg)
                    .text_xs()
                    .text_color(fg)
                    .child(format!(
                        "{} — {subject}",
                        pathfinder_core::truncate_chars(&hash, 8)
                    )),
            )
            .child(
                div()
                    .id("rv-nocommit")
                    .cursor_pointer()
                    .text_xs()
                    .text_color(fg)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.modal = ActiveModal::RevertOptions {
                            hash: h1.clone(),
                            subject: s1.clone(),
                            no_commit: !no_commit,
                        };
                        cx.notify();
                    }))
                    .child(format!(
                        "{} {}",
                        if no_commit { "☑" } else { "☐" },
                        t("revert.no_commit")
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
                        "m-rv-ok",
                        t("dialog.revert_title"),
                        p,
                        cx,
                        Box::new(move |a, _, cx| {
                            a.modal = ActiveModal::None;
                            a.revert_commit_with_options(&h_run, no_commit, cx);
                        }),
                    )),
            )
            .into_any_element(),
    )
}

pub(super) fn render_rebase_reword(
    app: &mut PathFinderApp,
    item_idx: usize,
    short_hash: String,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let muted = color_to_hsla(p.muted_fg);

    (
        cat.tf("dialog.rebase_reword_title", &[("hash", &short_hash)]),
        480.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(modal_field(
                t("field.new_commit_msg"),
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
                        "m-rw-ok",
                        t("common.save"),
                        p,
                        cx,
                        Box::new(move |a, _, cx| {
                            let msg = a.modal_input_1.read(cx).value().trim().to_string();
                            if msg.is_empty() {
                                let w = a.t("toast.fields_required").to_string();
                                a.notify_toast(ToastKind::Warning, w, cx);
                                return;
                            }
                            a.modal = ActiveModal::None;
                            a.set_rebase_custom_message(item_idx, msg, cx);
                        }),
                    )),
            )
            .into_any_element(),
    )
}
