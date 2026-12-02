mod lines;
mod meta;
mod row;
mod sidebar;

pub use meta::{
    BlameRowMeta, blame_row_meta, format_blame_date, is_blame_run_start, is_uncommitted_hash,
};

use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::{pill_btn, special_header};
use gpui_kit::component::resizable::{h_resizable, resizable_panel};
use gpui_kit::{Context, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder as _, px};
use pathfinder_git::BlameLine;
use std::rc::Rc;

/// Blame / Annotate Viewer with a searchable virtualized tracked-file selector
/// sidebar, virtualized blame lines, and parent-commit history navigation.
pub fn render_blame_view(
    app: &mut PathFinderApp,
    path: String,
    revision: Option<String>,
    lines: Rc<Vec<BlameLine>>,
    selected_line: Option<usize>,
    tracked_files: Rc<Vec<String>>,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let p = app.palette.clone();
    let cat = app.catalog.clone();
    let title = cat.t("view.blame_title").to_string();
    let bg = color_to_hsla(p.editor_bg);
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);

    let prev_rev = selected_line.and_then(|i| lines.get(i).and_then(|l| l.previous_commit.clone()));
    let path_prev = path.clone();
    let path_hist = path.clone();
    let has_path = !path.is_empty();

    let actions = div()
        .flex()
        .gap(px(6.0))
        .when(has_path, |el| {
            el.child(pill_btn(
                "bl-hist".into(),
                cat.t("view.file_history_title").to_string(),
                color_to_hsla(p.widget_bg),
                fg,
                cx.listener(move |this, _, _, cx| {
                    this.open_file_history(Some(path_hist.clone()), cx);
                }),
            ))
        })
        .when_some(prev_rev, |el, prev| {
            let short = &prev[..prev.len().min(7)];
            let prior_lbl = cat.tf("blame.prior_rev", &[("rev", short)]);
            el.child(pill_btn(
                "bl-prev".into(),
                prior_lbl,
                accent,
                accent_fg,
                cx.listener(move |this, _, _, cx| {
                    this.open_blame(Some(path_prev.clone()), Some(prev.clone()), cx);
                }),
            ))
        })
        .child(pill_btn(
            "bl-close".into(),
            cat.t("common.close").to_string(),
            color_to_hsla(p.widget_bg),
            muted,
            cx.listener(|this, _, _, cx| this.close_special_view(cx)),
        ))
        .into_any_element();

    let files_sidebar = sidebar::render_blame_sidebar(app, &path, &tracked_files, &p, &cat, cx);
    let lines_body = lines::render_blame_lines(app, &path, lines, &p, &cat, cx);

    let header_title = if path.is_empty() {
        title
    } else {
        format!(
            "{title} — {}{}",
            path,
            revision
                .as_deref()
                .map(|r| format!(" @ {}", &r[..r.len().min(7)]))
                .unwrap_or_default()
        )
    };

    div()
        .size_full()
        .flex()
        .flex_col()
        .bg(bg)
        .child(special_header(header_title, &p, actions))
        .child(
            div().flex_1().w_full().overflow_hidden().child(
                h_resizable("blame-split")
                    .child(
                        resizable_panel()
                            .size(px(260.0))
                            .size_range(px(160.0)..px(480.0))
                            .child(files_sidebar),
                    )
                    .child(resizable_panel().child(lines_body)),
            ),
        )
}
