mod controls;

use crate::state::{ActiveModal, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::working_tree::pane_header_with_slot;
use controls::{render_commit_actions, render_commit_flags};
use gpui_kit::component::Sizable;
use gpui_kit::component::input::Textarea;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled, Window, div, px,
};

pub fn render_commit_pane(
    app: &mut PathFinderApp,
    _window: &mut Window,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let p = app.palette.clone();
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();

    let bg = color_to_hsla(p.sidebar_bg);
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);

    let (staged_count, amend, signoff, no_verify, gpg) = app
        .active_tab()
        .map(|tab| {
            (
                tab.status.staged_count(),
                tab.commit_amend,
                tab.commit_signoff,
                tab.commit_no_verify,
                tab.commit_gpg_sign,
            )
        })
        .unwrap_or((0, false, false, false, false));

    let msg_val = app.commit_message_input.read(cx).value().to_string();
    let first_line_len = msg_val.lines().next().map(|l| l.chars().count()).unwrap_or(0);
    let subject_limit = app.settings.commit_subject_limit.max(20);
    let ruler_color = if app.settings.commit_line_length_guides && first_line_len > subject_limit {
        color_to_hsla(p.warning_fg)
    } else {
        muted
    };

    let header_right = div()
        .flex()
        .items_center()
        .gap(px(6.0))
        .text_xs()
        .child(
            div()
                .id("cmt-hist-btn")
                .cursor_pointer()
                .text_color(muted)
                .hover(move |s| s.text_color(fg))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.modal = ActiveModal::CommitMessageHistory;
                    cx.notify();
                }))
                .child(t("commit.recent")),
        )
        .child(
            div()
                .id("cmt-tpl-btn")
                .cursor_pointer()
                .text_color(muted)
                .hover(move |s| s.text_color(fg))
                .on_click(cx.listener(|this, _, w, cx| this.load_commit_template(w, cx)))
                .child(t("commit.template")),
        )
        .child(div().text_color(ruler_color).child(if app.settings.commit_line_length_guides {
            format!("{first_line_len}/{subject_limit} · {staged_count} {}", t("status.staged"))
        } else {
            format!("{staged_count} {}", t("status.staged"))
        }))
        .into_any_element();

    div()
        .size_full()
        .on_mouse_down(
            gpui_kit::MouseButton::Left,
            cx.listener(|a, _, _, cx| {
                a.focused_pane = crate::state::FocusedPane::Commit;
                cx.notify();
            }),
        )
        .flex()
        .flex_col()
        .bg(bg)
        .border_b_1()
        .border_color(border)
        .child(pane_header_with_slot(t("pane.commit"), &p, Some(header_right)))
        .child(
            div()
                .flex_1()
                .p(px(8.0))
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(
                    div()
                        .flex_1()
                        .min_h(px(85.0))
                        .child(Textarea::new(&app.commit_message_input).small().h_full()),
                )
                .child(render_commit_flags(&p, &cat, amend, signoff, no_verify, gpg, cx))
                .child(render_commit_actions(&p, &cat, amend, cx)),
        )
}
