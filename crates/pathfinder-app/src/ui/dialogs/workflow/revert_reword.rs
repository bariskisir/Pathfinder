use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, primary_btn, secondary_btn};
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder as _, px,
};
use pathfinder_core::PathFinderPalette;

pub(super) struct RevertDialogArgs {
    pub hash: String,
    pub subject: String,
    pub no_commit: bool,
    pub mainline: u32,
    pub parent_hashes: Vec<String>,
}

pub(super) fn render_revert(
    app: &mut PathFinderApp,
    args: RevertDialogArgs,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let RevertDialogArgs {
        hash,
        subject,
        no_commit,
        mainline,
        parent_hashes,
    } = args;
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let btn_bg = color_to_hsla(p.sidebar_bg);

    let h1 = hash.clone();
    let s1 = subject.clone();
    let parents_chk = parent_hashes.clone();
    let h_run = hash.clone();
    let is_merge = parent_hashes.len() >= 2;

    let mut parent_picker = div().flex().flex_col().gap(px(4.0));
    if is_merge {
        parent_picker = parent_picker.child(
            div()
                .text_xs()
                .text_color(muted)
                .child(t("revert.select_mainline_parent")),
        );
        for (idx, parent_sha) in parent_hashes.iter().enumerate() {
            let m_idx = (idx + 1) as u32;
            let selected = mainline == m_idx;
            let h_p = hash.clone();
            let s_p = subject.clone();
            let parents_p = parent_hashes.clone();
            let short_p = pathfinder_core::truncate_chars(parent_sha, 8).to_string();
            parent_picker = parent_picker.child(
                div()
                    .id(SharedString::from(format!("rv-parent-{m_idx}")))
                    .px(px(8.0))
                    .py(px(3.0))
                    .rounded(px(4.0))
                    .bg(btn_bg)
                    .cursor_pointer()
                    .text_xs()
                    .text_color(fg)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.modal = ActiveModal::RevertOptions {
                            hash: h_p.clone(),
                            subject: s_p.clone(),
                            no_commit,
                            mainline: m_idx,
                            parent_hashes: parents_p.clone(),
                        };
                        cx.notify();
                    }))
                    .child(format!(
                        "{} {} #{m_idx} ({short_p})",
                        if selected { "◉" } else { "○" },
                        t("revert.parent_label")
                    )),
            );
        }
    }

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
            .when(is_merge, |el| el.child(parent_picker))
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
                            mainline,
                            parent_hashes: parents_chk.clone(),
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
                            if is_merge {
                                a.revert_commit_with_mainline_async(
                                    &h_run,
                                    mainline.max(1),
                                    no_commit,
                                    cx,
                                );
                            } else {
                                a.revert_commit_with_options(&h_run, no_commit, cx);
                            }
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
