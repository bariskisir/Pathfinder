use crate::state::{ActiveModal, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{primary_btn, secondary_btn};
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, prelude::FluentBuilder as _, px,
};
use pathfinder_core::PathFinderPalette;

pub(super) fn render(
    app: &mut PathFinderApp,
    hash: String,
    subject: String,
    no_commit: bool,
    append_sha: bool,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let btn_bg = color_to_hsla(p.sidebar_bg);

    let h1 = hash.clone();
    let s1 = subject.clone();
    let h2 = hash.clone();
    let s2 = subject.clone();
    let h_run = hash.clone();

    (
        t("dialog.cherry_pick_title"),
        480.0,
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
                    .id("cp-nocommit")
                    .cursor_pointer()
                    .text_xs()
                    .text_color(fg)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.modal = ActiveModal::CherryPickOptions {
                            hash: h1.clone(),
                            subject: s1.clone(),
                            no_commit: !no_commit,
                            append_sha,
                        };
                        cx.notify();
                    }))
                    .child(format!(
                        "{} {}",
                        if no_commit { "☑" } else { "☐" },
                        t("cherry_pick.no_commit")
                    )),
            )
            .when(!no_commit, |el| {
                el.child(
                    div()
                        .id("cp-append-x")
                        .cursor_pointer()
                        .text_xs()
                        .text_color(fg)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.modal = ActiveModal::CherryPickOptions {
                                hash: h2.clone(),
                                subject: s2.clone(),
                                no_commit,
                                append_sha: !append_sha,
                            };
                            cx.notify();
                        }))
                        .child(format!(
                            "{} {}",
                            if append_sha { "☑" } else { "☐" },
                            t("cherry_pick.append_sha")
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
                    .child(primary_btn(
                        "m-cp-ok",
                        t("journal.cherry_pick"),
                        p,
                        cx,
                        Box::new(move |a, _, cx| {
                            a.modal = ActiveModal::None;
                            a.cherry_pick_with_options(&h_run, no_commit, append_sha, cx);
                        }),
                    )),
            )
            .into_any_element(),
    )
}
