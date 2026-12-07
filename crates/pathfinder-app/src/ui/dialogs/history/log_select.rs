use crate::state::{ActiveModal, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::secondary_btn;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::PathFinderPalette;

pub(super) fn render_select_commit_message_from_log(
    app: &mut PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let btn_bg = color_to_hsla(p.sidebar_bg);
    let hover = color_to_hsla(p.list_hover_bg);

    let mut entries: Vec<(String, String)> = Vec::new();
    if let Some(tab) = app.active_tab() {
        let source = if !tab.log_commits.is_empty() {
            tab.log_commits
                .iter()
                .take(30)
                .map(|c| {
                    let full = if c.body.trim().is_empty() {
                        c.subject.clone()
                    } else {
                        format!("{}\n\n{}", c.subject, c.body.trim())
                    };
                    (c.short_hash.clone(), full)
                })
                .collect::<Vec<_>>()
        } else {
            tab.journal
                .iter()
                .take(30)
                .map(|r| (r.commit.short_hash.clone(), r.commit.subject.clone()))
                .collect::<Vec<_>>()
        };
        entries.extend(source);
    }
    for msg in &app.settings.recent_commit_messages {
        if !entries.iter().any(|(_, m)| m == msg) {
            entries.push(("hist".to_string(), msg.clone()));
        }
    }

    let mut list = div()
        .id("sel-log-msg-list")
        .max_h(px(300.0))
        .overflow_y_scrollbar()
        .flex()
        .flex_col()
        .gap(px(4.0));
    if entries.is_empty() {
        list = list.child(
            div()
                .text_xs()
                .text_color(muted)
                .child(t("commit.no_recent")),
        );
    } else {
        for (i, (tag, msg)) in entries.into_iter().enumerate() {
            let first_line = msg.lines().next().unwrap_or("").to_string();
            let chosen = msg.clone();
            list = list.child(
                div()
                    .id(SharedString::from(format!("slm-{i}")))
                    .p(px(7.0))
                    .rounded(px(4.0))
                    .bg(btn_bg)
                    .border_1()
                    .border_color(border)
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover))
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .text_xs()
                    .on_click(cx.listener(move |this, _, w, cx| {
                        this.commit_message_input
                            .update(cx, |s, cx| s.set_value(chosen.clone(), w, cx));
                        this.modal = ActiveModal::CommitDialog;
                        cx.notify();
                    }))
                    .child(div().font_family("Consolas").text_color(accent).child(tag))
                    .child(
                        div()
                            .flex_1()
                            .text_color(fg)
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .child(first_line),
                    ),
            );
        }
    }

    (
        t("dialog.select_msg_from_log_title"),
        540.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(list)
            .child(div().flex().justify_end().child(secondary_btn(
                "m-back-commit",
                t("common.cancel"),
                p,
                cx,
                Box::new(|a, _, cx| {
                    a.modal = ActiveModal::CommitDialog;
                    cx.notify();
                }),
            )))
            .into_any_element(),
    )
}
