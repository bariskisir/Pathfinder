use super::inspector_file_bar::render_file_action_bar;
use super::inspector_files::render_files_list;
use super::inspector_footer::render_footer;
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::working_tree::render_diff_body;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, Styled, div,
    prelude::FluentBuilder as _, px,
};
use pathfinder_core::PathFinderPalette;
use pathfinder_git::DiffScope;
use std::collections::HashSet;
use std::rc::Rc;

pub(super) fn render(
    app: &mut PathFinderApp,
    hash: String,
    selected_file_idx: usize,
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

    let (commit_opt, sig, note, files, diffs) = app
        .active_tab()
        .map(|t| {
            let cm = t
                .log_graph
                .iter()
                .chain(t.journal.iter())
                .find(|r| r.commit.hash == hash)
                .map(|r| r.commit.clone());
            (
                cm,
                t.selected_commit_sig.clone(),
                t.selected_commit_note.clone(),
                t.selected_commit_files.clone(),
                t.selected_commit_diffs.clone(),
            )
        })
        .unwrap_or_else(|| (None, None, None, Rc::new(Vec::new()), Rc::new(Vec::new())));

    let subject = commit_opt
        .as_ref()
        .map(|c| c.subject.clone())
        .unwrap_or_else(|| hash.clone());
    let body_txt = commit_opt
        .as_ref()
        .map(|c| c.body.clone())
        .unwrap_or_default();
    let author_line = commit_opt
        .as_ref()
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
        "B" => Some(t("log.sig_bad")),
        _ => None,
    });

    let flist = render_files_list(&hash, &files, selected_file_idx, p, &cat, cx);
    let empty_sel = HashSet::new();
    let active_file_path = files.get(selected_file_idx).map(|f| f.path.clone());
    let file_action_bar = active_file_path.map(|fp| render_file_action_bar(&hash, fp, p, &cat, cx));

    let diff_scroll = app
        .active_tab()
        .map(|t| t.commit_diff_scroll_handle.clone())
        .unwrap_or_else(gpui_kit::component::VirtualListScrollHandle::new);
    let diff_box = div()
        .flex_1()
        .min_w(px(0.0))
        .h_full()
        .flex()
        .flex_col()
        .overflow_hidden()
        .when_some(file_action_bar, |el, bar| el.child(bar))
        .child(render_diff_body(
            diffs.first(),
            &DiffScope::WorkingTreeVsHead,
            app.settings.diff_mode,
            &empty_sel,
            p,
            &cat,
            false,
            diff_scroll,
            cx,
        ));

    let footer = render_footer(&hash, &subject, p, &cat, cx);
    let note_prefix = t("journal.note");

    (
        format!(
            "{} — {}",
            t("dialog.commit_inspector_title"),
            &hash[..hash.len().min(10)]
        ),
        0.0,
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .overflow_hidden()
            .child(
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
                    }),
            )
            .child(
                div()
                    .flex_1()
                    .min_h(px(0.0))
                    .w_full()
                    .flex()
                    .gap(px(8.0))
                    .overflow_hidden()
                    .child(flist)
                    .child(diff_box),
            )
            .child(footer)
            .into_any_element(),
    )
}
