use crate::foundation::PathFinderPalette;
use crate::git::ResetMode;
use crate::state::{ActiveModal, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{danger_btn, primary_btn, secondary_btn};
use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::{
    AnyElement, Context, FontWeight, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, div, px,
};

pub(super) fn question_circle_badge(p: &PathFinderPalette) -> AnyElement {
    div()
        .w(px(44.0))
        .h(px(44.0))
        .flex_shrink_0()
        .rounded(px(22.0))
        .bg(color_to_hsla(p.git_added))
        .flex()
        .items_center()
        .justify_center()
        .text_color(gpui_kit::white())
        .text_xl()
        .font_weight(FontWeight::BOLD)
        .child("?")
        .into_any_element()
}

pub(super) fn warning_triangle_badge(p: &PathFinderPalette) -> AnyElement {
    div()
        .w(px(44.0))
        .h(px(44.0))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .child(Icon::new(IconName::TriangleAlert).size(px(38.0)).text_color(color_to_hsla(p.warning_fg)))
        .into_any_element()
}

pub(super) fn render_push_confirm(
    app: &mut PathFinderApp,
    branch: String,
    remote: String,
    target: crate::state::types::PushTarget,
    origin: uuid::Uuid,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let dont_show = app.push_confirm_dont_show;

    let heading = cat.tf(
        if target == crate::state::types::PushTarget::Tag {
            "confirm.push_tag_heading"
        } else {
            "confirm.push_heading"
        },
        &[("branch", &branch)],
    );
    let summary = cat.tf("confirm.push_summary", &[("remote", &remote)]);

    (
        t("dialog.push_confirm_title"),
        460.0,
        div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .child(
                div().flex().items_start().gap(px(14.0)).child(question_circle_badge(p)).child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .child(div().text_sm().font_weight(FontWeight::BOLD).text_color(fg).child(heading))
                        .child(div().text_xs().text_color(muted).child(summary))
                        .child(div().h(px(1.0)).w_full().mt(px(4.0)).bg(border)),
                ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .child(
                        div()
                            .id("push-confirm-dont-show")
                            .debug_selector(|| "push-confirm-dont-show".to_string())
                            .cursor_pointer()
                            .text_xs()
                            .text_color(fg)
                            .on_click(cx.listener(|a, _, _, cx| {
                                a.push_confirm_dont_show = !a.push_confirm_dont_show;
                                cx.notify();
                            }))
                            .child(format!(
                                "{} {}",
                                if dont_show { "☑" } else { "☐" },
                                t("confirm.dont_show_again")
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(primary_btn(
                                "push-confirm-ok",
                                t("toolbar.push"),
                                p,
                                cx,
                                Box::new(move |a, _, cx| {
                                    if a.active_session() != Some(origin) {
                                        return;
                                    }
                                    if a.push_confirm_dont_show {
                                        a.settings.confirm_before_push = false;
                                        a.persist_settings();
                                    }
                                    a.modal = ActiveModal::None;
                                    a.send_push(branch.clone(), remote.clone(), target, cx);
                                }),
                            ))
                            .child(secondary_btn(
                                "m-cancel",
                                t("common.cancel"),
                                p,
                                cx,
                                Box::new(|a, _, cx| {
                                    a.modal = ActiveModal::None;
                                    cx.notify();
                                }),
                            )),
                    ),
            )
            .into_any_element(),
    )
}

pub(super) fn render_reset_confirm(
    app: &mut PathFinderApp,
    branch: String,
    hash: String,
    short_hash: String,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);

    let heading = cat.tf("confirm.reset_heading", &[("branch", &branch), ("hash", &short_hash)]);

    (
        t("dialog.reset_title"),
        460.0,
        div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .child(
                div().flex().items_start().gap(px(14.0)).child(question_circle_badge(p)).child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .child(div().text_sm().font_weight(FontWeight::BOLD).text_color(fg).child(heading))
                        .child(div().text_xs().text_color(muted).child(t("confirm.reset_warning")))
                        .child(div().h(px(1.0)).w_full().mt(px(4.0)).bg(border)),
                ),
            )
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(danger_btn(
                        "reset-confirm-ok",
                        t("log.reset"),
                        p,
                        cx,
                        Box::new(move |a, _, cx| {
                            a.modal = ActiveModal::None;
                            let tgt = hash.clone();
                            let busy = a.t("busy.resetting").to_string();
                            let ok = a.tf("toast.reset_to", &[("target", &short_hash)]);
                            a.run_async_git_op(busy, ok, move |repo| repo.reset(&tgt, ResetMode::Hard), cx);
                        }),
                    ))
                    .child(secondary_btn(
                        "m-cancel",
                        t("common.cancel"),
                        p,
                        cx,
                        Box::new(|a, _, cx| {
                            a.modal = ActiveModal::None;
                            cx.notify();
                        }),
                    )),
            )
            .into_any_element(),
    )
}

#[path = "recovery.rs"]
mod recovery;
pub(super) use recovery::render_abort_operation_confirm;
pub(super) use recovery::render_clear_stashes_confirm;
pub(super) use recovery::render_undo_last_commit_confirm;
