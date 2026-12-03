use super::commit_picker::{render_blame_commit_dropdown, render_blame_highlight_row};
use super::meta::format_blame_date;
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, prelude::FluentBuilder as _, px,
};
use pathfinder_core::{Catalog, PathFinderPalette};
use pathfinder_git::CommitEntry;

fn format_commit_summary(c: &CommitEntry) -> String {
    let date = format_blame_date(c.author_timestamp);
    format!(
        "{date} · {} · {} · {}",
        c.short_hash, c.author_name, c.subject
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_blame_commit_bar(
    app: &PathFinderApp,
    path: &str,
    revision: Option<&str>,
    file_commits: &[CommitEntry],
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let panel = color_to_hsla(p.panel_bg);
    let widget = color_to_hsla(p.widget_bg);
    let border = color_to_hsla(p.border);
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let accent = color_to_hsla(p.accent_blue);
    let hover = color_to_hsla(p.list_hover_bg);

    let active_idx = revision.and_then(|rev| {
        file_commits
            .iter()
            .position(|c| c.hash == rev || c.short_hash == rev || c.hash.starts_with(rev))
    });
    let current_label = if let Some(idx) = active_idx {
        format_commit_summary(&file_commits[idx])
    } else if let Some(first) = file_commits.first() {
        format!(
            "{} — {}",
            cat.t("blame.latest_revision"),
            format_commit_summary(first)
        )
    } else {
        cat.t("blame.latest_revision").to_string()
    };

    let older_hash = match active_idx {
        Some(idx) => file_commits.get(idx + 1).map(|c| c.hash.clone()),
        None => file_commits.get(1).map(|c| c.hash.clone()),
    };
    let newer_target: Option<Option<String>> = match active_idx {
        Some(0) => Some(None),
        Some(idx) => file_commits.get(idx - 1).map(|c| Some(c.hash.clone())),
        None => None,
    };

    let (path_older, path_newer) = (path.to_string(), path.to_string());
    let count_s = file_commits.len().to_string();
    let count_lbl = cat.tf("blame.commit_count", &[("count", &count_s)]);

    let top_row = div()
        .h(px(28.0))
        .w_full()
        .px(px(8.0))
        .flex()
        .items_center()
        .gap(px(6.0))
        .text_xs()
        .child(
            div()
                .text_color(muted)
                .whitespace_nowrap()
                .child(cat.t("blame.view_commit").to_string()),
        )
        .child(
            div()
                .id("blame-commit-picker-toggle")
                .debug_selector(|| "blame-commit-picker-toggle".to_string())
                .flex_1()
                .min_w(px(0.0))
                .h(px(22.0))
                .px(px(8.0))
                .rounded(px(3.0))
                .bg(color_to_hsla(p.editor_bg))
                .border_1()
                .border_color(if app.blame_commit_picker_open {
                    accent
                } else {
                    border
                })
                .cursor_pointer()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(6.0))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.blame_commit_picker_open = !this.blame_commit_picker_open;
                    cx.notify();
                }))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_color(fg)
                        .child(current_label),
                )
                .child(
                    div()
                        .text_color(muted)
                        .child(if app.blame_commit_picker_open {
                            "▴"
                        } else {
                            "▾"
                        }),
                ),
        )
        .child(div().text_color(muted).whitespace_nowrap().child(count_lbl))
        .when_some(older_hash, |el, h| {
            el.child(
                div()
                    .id("blame-commit-older")
                    .debug_selector(|| "blame-commit-older".to_string())
                    .px(px(6.0))
                    .py(px(2.0))
                    .rounded(px(3.0))
                    .bg(widget)
                    .border_1()
                    .border_color(border)
                    .cursor_pointer()
                    .text_color(fg)
                    .hover(move |s| s.bg(hover))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.open_blame(Some(path_older.clone()), Some(h.clone()), cx);
                    }))
                    .child("‹"),
            )
        })
        .when_some(newer_target, |el, rev_opt| {
            el.child(
                div()
                    .id("blame-commit-newer")
                    .debug_selector(|| "blame-commit-newer".to_string())
                    .px(px(6.0))
                    .py(px(2.0))
                    .rounded(px(3.0))
                    .bg(widget)
                    .border_1()
                    .border_color(border)
                    .cursor_pointer()
                    .text_color(fg)
                    .hover(move |s| s.bg(hover))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.open_blame(Some(path_newer.clone()), rev_opt.clone(), cx);
                    }))
                    .child("›"),
            )
        });

    let mut bar = div()
        .w_full()
        .bg(panel)
        .border_b_1()
        .border_color(border)
        .flex()
        .flex_col()
        .child(top_row)
        .child(render_blame_highlight_row(app, p, cat, cx));

    if app.blame_commit_picker_open {
        bar = bar.child(render_blame_commit_dropdown(
            path,
            revision,
            active_idx,
            file_commits,
            p,
            cat,
            cx,
        ));
    }

    bar.into_any_element()
}
