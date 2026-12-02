use crate::state::{ActiveModal, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{primary_btn, secondary_btn};
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, px,
};
use pathfinder_core::{Catalog, PathFinderPalette};

pub(super) fn render_options(
    amend: bool,
    signoff: bool,
    no_verify: bool,
    gpg: bool,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);

    div()
        .flex()
        .flex_wrap()
        .gap(px(10.0))
        .text_xs()
        .text_color(fg)
        .child(
            div()
                .id("cd-amend")
                .cursor_pointer()
                .on_click(cx.listener(|this, _, w, cx| {
                    this.toggle_commit_amend(w, cx);
                }))
                .child(format!(
                    "{} {}",
                    if amend { "☑" } else { "☐" },
                    t("commit.amend")
                )),
        )
        .child(
            div()
                .id("cd-signoff")
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| {
                    if let Some(t) = this.active_tab_mut() {
                        t.commit_signoff = !t.commit_signoff;
                    }
                    cx.notify();
                }))
                .child(format!(
                    "{} {}",
                    if signoff { "☑" } else { "☐" },
                    t("commit.signoff")
                )),
        )
        .child(
            div()
                .id("cd-noverify")
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| {
                    if let Some(t) = this.active_tab_mut() {
                        t.commit_no_verify = !t.commit_no_verify;
                    }
                    cx.notify();
                }))
                .child(format!(
                    "{} {}",
                    if no_verify { "☑" } else { "☐" },
                    t("commit.no_verify")
                )),
        )
        .child(
            div()
                .id("cd-gpg")
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| {
                    if let Some(t) = this.active_tab_mut() {
                        t.commit_gpg_sign = !t.commit_gpg_sign;
                    }
                    cx.notify();
                }))
                .child(format!(
                    "{} {}",
                    if gpg { "☑" } else { "☐" },
                    t("commit.gpg")
                )),
        )
}

pub(super) fn render_footer(
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let t = |k: &str| cat.t(k).to_string();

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
        .child(secondary_btn(
            "cd-ok-push",
            format!("{} {}", t("commit.button"), t("commit.and_push")),
            p,
            cx,
            Box::new(|a, w, cx| {
                a.commit_from_dialog(true, w, cx);
            }),
        ))
        .child(primary_btn(
            "cd-ok",
            t("commit.button"),
            p,
            cx,
            Box::new(|a, w, cx| {
                a.commit_from_dialog(false, w, cx);
            }),
        ))
}
