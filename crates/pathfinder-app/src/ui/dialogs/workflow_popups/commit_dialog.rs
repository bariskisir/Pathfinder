use super::commit_controls::{render_footer, render_options};
use super::commit_files_list::render_files_section;
use crate::state::{ActiveModal, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use gpui_kit::component::Sizable;
use gpui_kit::component::input::Textarea;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, px,
};
use pathfinder_core::PathFinderPalette;

pub(super) fn render(
    app: &mut PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();

    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let accent = color_to_hsla(p.accent_blue);

    let (changed_files, checked_set, amend, signoff, no_verify, gpg) = app
        .active_tab()
        .map(|t| {
            let files: Vec<(String, &'static str, bool)> = t
                .status
                .entries
                .iter()
                .filter(|e| !e.is_unchanged() && !e.is_ignored())
                .map(|e| {
                    (
                        e.path.clone(),
                        e.primary_change_kind().short_badge(),
                        e.is_staged(),
                    )
                })
                .collect();
            (
                files,
                t.commit_checked_files.clone(),
                t.commit_amend,
                t.commit_signoff,
                t.commit_no_verify,
                t.commit_gpg_sign,
            )
        })
        .unwrap_or_default();

    let msg_text = app.commit_message_input.read(cx).value().to_string();
    let first_line_len = msg_text
        .lines()
        .next()
        .map(|l| l.chars().count())
        .unwrap_or(0);
    let limit = app.settings.commit_subject_limit.max(40);
    let over_limit = first_line_len > limit;

    let files_section = render_files_section(&changed_files, &checked_set, p, &cat, cx);

    (
        t("dialog.commit_title"),
        620.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(files_section)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_xs()
                    .child(
                        div()
                            .text_color(if over_limit {
                                color_to_hsla(p.warning_fg)
                            } else {
                                muted
                            })
                            .child(format!(
                                "{} ({first_line_len}/{limit})",
                                t("commit.message_label")
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(px(10.0))
                            .child(
                                div()
                                    .id("cd-from-log")
                                    .cursor_pointer()
                                    .text_color(accent)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.modal = ActiveModal::SelectCommitMessageFromLog;
                                        cx.notify();
                                    }))
                                    .child(t("commit.select_from_log")),
                            )
                            .child(
                                div()
                                    .id("cd-tpl")
                                    .cursor_pointer()
                                    .text_color(fg)
                                    .on_click(cx.listener(|this, _, w, cx| {
                                        this.load_commit_template(w, cx);
                                    }))
                                    .child(t("commit.template")),
                            ),
                    ),
            )
            .child(
                div()
                    .h(px(130.0))
                    .child(Textarea::new(&app.commit_message_input).small().h_full()),
            )
            .child(render_options(amend, signoff, no_verify, gpg, p, &cat, cx))
            .child(render_footer(p, &cat, cx))
            .into_any_element(),
    )
}
