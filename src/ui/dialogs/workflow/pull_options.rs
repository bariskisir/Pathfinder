use crate::foundation::PathFinderPalette;
use crate::git::PullMode;
use crate::state::{ActiveModal, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, primary_btn, secondary_btn};
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString, StatefulInteractiveElement, Styled,
    div, px,
};

pub(super) fn render(
    app: &mut PathFinderApp,
    mode: PullMode,
    autostash: bool,
    prune: bool,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();

    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);
    let btn_bg = color_to_hsla(p.sidebar_bg);

    let mode_btn = |m: PullMode, lbl: String| {
        let on = mode == m;
        div()
            .id(SharedString::from(format!("pm-{m:?}")))
            .px(px(8.0))
            .py(px(4.0))
            .rounded(px(3.0))
            .cursor_pointer()
            .text_xs()
            .bg(if on { accent } else { btn_bg })
            .text_color(if on { accent_fg } else { muted })
            .on_click(cx.listener(move |this, _, _, cx| {
                this.modal = ActiveModal::PullOptions { mode: m, autostash, prune };
                cx.notify();
            }))
            .child(lbl)
    };

    (
        t("dialog.pull_title"),
        480.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(modal_field(t("field.remote_upstream_opt"), &app.modal_input_1, muted))
            .child(modal_field(t("field.branch_opt"), &app.modal_input_2, muted))
            .child(
                div()
                    .flex()
                    .gap(px(6.0))
                    .child(mode_btn(PullMode::Merge, t("toolbar.merge")))
                    .child(mode_btn(PullMode::Rebase, t("toolbar.rebase")))
                    .child(mode_btn(PullMode::FastForwardOnly, t("pull.ff_only"))),
            )
            .child(
                div()
                    .flex()
                    .gap(px(14.0))
                    .text_xs()
                    .text_color(fg)
                    .child(
                        div()
                            .id("pull-autostash")
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.modal = ActiveModal::PullOptions { mode, autostash: !autostash, prune };
                                cx.notify();
                            }))
                            .child(format!("{} --autostash", if autostash { "☑" } else { "☐" })),
                    )
                    .child(
                        div()
                            .id("pull-prune")
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.modal = ActiveModal::PullOptions { mode, autostash, prune: !prune };
                                cx.notify();
                            }))
                            .child(format!("{} --prune", if prune { "☑" } else { "☐" })),
                    ),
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
                    .child(secondary_btn(
                        "m-pull-fetch",
                        t("pull.fetch_only"),
                        p,
                        cx,
                        Box::new(move |a, _, cx| {
                            let remote = a.modal_input_1.read(cx).value().trim().to_owned();
                            let remote = (!remote.is_empty()).then_some(remote);
                            a.modal = ActiveModal::None;
                            a.fetch_with_options(remote, false, prune, a.settings.fetch_tags, cx);
                        }),
                    ))
                    .child(primary_btn(
                        "m-pull-ok",
                        t("toolbar.pull"),
                        p,
                        cx,
                        Box::new(move |a, _, cx| {
                            let r = a.modal_input_1.read(cx).value().trim().to_string();
                            let b = a.modal_input_2.read(cx).value().trim().to_string();
                            let branch = (!b.is_empty()).then_some(b);
                            let remote = if !r.is_empty() {
                                Some(r)
                            } else if branch.is_some() {
                                a.active_tab().and_then(|t| {
                                    t.remotes
                                        .iter()
                                        .find(|rem| rem.name == "origin")
                                        .or_else(|| t.remotes.first())
                                        .map(|rem| rem.name.clone())
                                })
                            } else {
                                None
                            };
                            a.modal = ActiveModal::None;
                            a.pull_with_options(remote, branch, mode, autostash, prune, cx);
                        }),
                    )),
            )
            .into_any_element(),
    )
}
