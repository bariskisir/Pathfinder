use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::AppActionFn;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, px,
};
use pathfinder_core::{Catalog, PathFinderPalette};

pub(super) fn render_commit_flags(
    p: &PathFinderPalette,
    cat: &Catalog,
    amend: bool,
    signoff: bool,
    no_verify: bool,
    gpg: bool,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let muted = color_to_hsla(p.muted_fg);
    let sel_bg = color_to_hsla(p.list_active_selection_bg);
    let sel_fg = color_to_hsla(p.list_active_selection_fg);
    let widget_bg = color_to_hsla(p.widget_bg);

    let chk = |id: &'static str, label: String, on: bool, on_tap: AppActionFn| {
        div()
            .id(id)
            .px(px(6.0))
            .py(px(2.0))
            .rounded(px(3.0))
            .cursor_pointer()
            .text_xs()
            .bg(if on { sel_bg } else { widget_bg })
            .text_color(if on { sel_fg } else { muted })
            .on_click(cx.listener(move |this, _, w, cx| on_tap(this, w, cx)))
            .child(format!("{} {label}", if on { "☑" } else { "☐" }))
    };

    div()
        .flex()
        .flex_wrap()
        .gap(px(4.0))
        .child(chk(
            "cmt-amend",
            cat.t("commit.amend").to_string(),
            amend,
            Box::new(crate::state::PathFinderApp::toggle_commit_amend),
        ))
        .child(chk(
            "cmt-signoff",
            cat.t("commit.signoff").to_string(),
            signoff,
            Box::new(|a, _, cx| {
                if let Some(tab) = a.active_tab_mut() {
                    tab.commit_signoff = !tab.commit_signoff;
                }
                cx.notify();
            }),
        ))
        .child(chk(
            "cmt-noverify",
            cat.t("commit.no_verify").to_string(),
            no_verify,
            Box::new(|a, _, cx| {
                if let Some(tab) = a.active_tab_mut() {
                    tab.commit_no_verify = !tab.commit_no_verify;
                }
                cx.notify();
            }),
        ))
        .child(chk(
            "cmt-gpg",
            cat.t("commit.gpg").to_string(),
            gpg,
            Box::new(|a, _, cx| {
                if let Some(tab) = a.active_tab_mut() {
                    tab.commit_gpg_sign = !tab.commit_gpg_sign;
                }
                cx.notify();
            }),
        ))
}

pub(super) fn render_commit_actions(
    p: &PathFinderPalette,
    cat: &Catalog,
    amend: bool,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);
    let hover = color_to_hsla(p.accent_blue_hover);
    let widget_bg = color_to_hsla(p.widget_bg);

    div()
        .flex()
        .items_center()
        .gap(px(6.0))
        .child(
            div()
                .id("btn-commit")
                .flex_1()
                .py(px(5.0))
                .rounded(px(4.0))
                .bg(accent)
                .text_color(accent_fg)
                .text_xs()
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .text_center()
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .on_click(cx.listener(|this, _, w, cx| {
                    this.commit_from_panel(false, w, cx);
                }))
                .child(if amend {
                    format!("{} {}", cat.t("commit.amend"), cat.t("commit.button"))
                } else {
                    cat.t("commit.button").to_string()
                }),
        )
        .child(
            div()
                .id("btn-commit-push")
                .px(px(8.0))
                .py(px(5.0))
                .rounded(px(4.0))
                .bg(widget_bg)
                .border_1()
                .border_color(border)
                .text_color(fg)
                .text_xs()
                .cursor_pointer()
                .on_click(cx.listener(|this, _, w, cx| {
                    this.commit_from_panel(true, w, cx);
                }))
                .child(cat.t("commit.and_push").to_string()),
        )
        .child(
            div()
                .id("btn-undo-commit")
                .px(px(7.0))
                .py(px(5.0))
                .rounded(px(4.0))
                .bg(widget_bg)
                .border_1()
                .border_color(border)
                .text_color(muted)
                .text_xs()
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| this.request_undo_last_commit(cx)))
                .child(cat.t("commit.undo").to_string()),
        )
}
