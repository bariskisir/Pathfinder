use crate::theme_bridge::color_to_hsla;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    InteractiveElement, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder as _, px,
};
use pathfinder_core::{Catalog, PathFinderPalette};
use pathfinder_git::{CommitEntry, CommitSignatureInfo};

pub(super) fn render_commit_meta_card(
    hash: String,
    commit_opt: Option<&CommitEntry>,
    sig: Option<CommitSignatureInfo>,
    note: Option<String>,
    p: &PathFinderPalette,
    cat: &Catalog,
) -> impl IntoElement + use<> {
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let btn_bg = color_to_hsla(p.sidebar_bg);
    let note_prefix = cat.t("journal.note").to_string();

    let subject = commit_opt
        .map(|c| c.subject.clone())
        .unwrap_or_else(|| hash.clone());
    let body_txt = commit_opt.map(|c| c.body.clone()).unwrap_or_default();
    let author_line = commit_opt
        .map(|c| {
            let date = chrono::DateTime::from_timestamp(c.author_timestamp, 0)
                .map(|dt| dt.format("%Y-%m-%d %H:%M:%S").to_string())
                .unwrap_or_default();
            format!("{} <{}> · {}", c.author_name, c.author_email, date)
        })
        .unwrap_or_default();
    let sig_badge = sig.and_then(|s| match s.status_code.as_str() {
        "G" => Some(cat.tf("log.sig_valid", &[("signer", &s.signer)])),
        "U" => Some(cat.tf("log.sig_untrusted", &[("signer", &s.signer)])),
        "B" => Some(cat.t("log.sig_bad").to_string()),
        _ => None,
    });

    div()
        .flex_shrink_0()
        .p(px(8.0))
        .rounded(px(4.0))
        .bg(btn_bg)
        .border_1()
        .border_color(border)
        .flex()
        .flex_col()
        .gap(px(4.0))
        .child(
            div()
                .text_sm()
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .text_color(fg)
                .child(subject),
        )
        .child(div().text_xs().text_color(muted).child(author_line))
        .child(
            div()
                .font_family("Consolas")
                .text_xs()
                .text_color(accent)
                .child(hash),
        )
        .when_some(sig_badge, |el, badge| {
            el.child(
                div()
                    .text_xs()
                    .text_color(color_to_hsla(p.git_added))
                    .child(badge),
            )
        })
        .when_some(note, |el, n| {
            el.child(
                div()
                    .text_xs()
                    .text_color(fg)
                    .child(format!("{note_prefix}: {n}")),
            )
        })
        .when(!body_txt.is_empty(), |el| {
            el.child(
                div()
                    .id("ci-body-scroll")
                    .max_h(px(120.0))
                    .overflow_y_scrollbar()
                    .text_xs()
                    .text_color(muted)
                    .child(body_txt),
            )
        })
}
