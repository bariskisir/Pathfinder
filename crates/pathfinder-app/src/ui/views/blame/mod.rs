mod commit_bar;
mod commit_picker;
mod line_history;
mod lines;
mod meta;
mod row;
mod sidebar;

pub use meta::{
    BlameRowMeta, blame_row_meta, format_blame_date, is_blame_run_start, is_uncommitted_hash,
};

use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::working_tree::{PaneTabSpec, render_pane_tab_header};
use gpui_kit::component::resizable::{h_resizable, resizable_panel};
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, prelude::FluentBuilder as _, px,
};
use pathfinder_git::{BlameLine, CommitEntry};
use std::rc::Rc;

/// Blame / Annotate Viewer matching Screenshot 185:
/// Compact 5-item menu bar (`File | Edit | View | Go To | Window`, no toolbar),
/// `Document` header, 2-row `View Commit` + `Highlight` bar, compact deduplicated run gutter,
/// and bottom `History of current line` panel.
#[allow(clippy::too_many_arguments)]
pub fn render_blame_view(
    app: &mut PathFinderApp,
    path: String,
    revision: Option<String>,
    lines: Rc<Vec<BlameLine>>,
    selected_line: Option<usize>,
    tracked_files: Rc<Vec<String>>,
    file_commits: Rc<Vec<CommitEntry>>,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let p = app.palette.clone();
    let cat = app.catalog.clone();
    let bg = color_to_hsla(p.editor_bg);
    let title_bg = color_to_hsla(p.title_bar_bg);
    let border = color_to_hsla(p.border);
    let fg = color_to_hsla(p.tab_active_fg);
    let muted = color_to_hsla(p.muted_fg);
    let accent = color_to_hsla(p.accent_blue);
    let hover = color_to_hsla(p.list_hover_bg);

    let prev_rev = selected_line.and_then(|i| lines.get(i).and_then(|l| l.previous_commit.clone()));
    let path_prev = path.clone();
    let path_hist = path.clone();
    let path_reload = path.clone();
    let rev_reload = revision.clone();
    let has_path = !path.is_empty();

    let menu_item = |id: &'static str, label: String| {
        div()
            .id(id)
            .px(px(6.0))
            .py(px(2.0))
            .rounded(px(3.0))
            .cursor_pointer()
            .text_xs()
            .text_color(fg)
            .hover(move |s| s.bg(hover))
            .child(label)
    };

    // Compact 5-item menu bar (NO toolbar, matching Screenshot 185)
    let menu_strip = div()
        .h(px(24.0))
        .w_full()
        .px(px(6.0))
        .bg(title_bg)
        .border_b_1()
        .border_color(border)
        .flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(2.0))
                .child(
                    menu_item("bl-menu-file", cat.t("menu.file").to_string()).on_click(
                        cx.listener(move |this, _, _, cx| {
                            if !path_reload.is_empty() {
                                this.open_blame(Some(path_reload.clone()), rev_reload.clone(), cx);
                            }
                        }),
                    ),
                )
                .child(menu_item("bl-menu-edit", cat.t("menu.edit").to_string()))
                .child(
                    menu_item("bl-menu-view", cat.t("menu.view").to_string()).on_click(
                        cx.listener(|this, _, _, cx| {
                            this.blame_commit_picker_open = !this.blame_commit_picker_open;
                            cx.notify();
                        }),
                    ),
                )
                .child(
                    menu_item("bl-menu-goto", cat.t("menu.goto").to_string()).on_click(
                        cx.listener({
                            let p_hist = path_hist.clone();
                            move |this, _, _, cx| {
                                if !p_hist.is_empty() {
                                    this.open_file_history(Some(p_hist.clone()), cx);
                                }
                            }
                        }),
                    ),
                )
                .child(
                    menu_item("bl-menu-window", cat.t("menu.window").to_string())
                        .on_click(cx.listener(|this, _, _, cx| this.close_special_view(cx))),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .when(has_path, |el| {
                    el.child(
                        div()
                            .id("bl-hist")
                            .debug_selector(|| "bl-hist".to_string())
                            .px(px(6.0))
                            .py(px(1.5))
                            .rounded(px(3.0))
                            .cursor_pointer()
                            .text_xs()
                            .text_color(fg)
                            .hover(move |s| s.bg(hover))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.open_file_history(Some(path_hist.clone()), cx);
                            }))
                            .child(cat.t("view.file_history_title").to_string()),
                    )
                })
                .when_some(prev_rev, |el, prev| {
                    let short = pathfinder_core::truncate_chars(&prev, 7);
                    let prior_lbl = cat.tf("blame.prior_rev", &[("rev", short)]);
                    el.child(
                        div()
                            .id("bl-prev")
                            .debug_selector(|| "bl-prev".to_string())
                            .px(px(6.0))
                            .py(px(1.5))
                            .rounded(px(3.0))
                            .cursor_pointer()
                            .text_xs()
                            .text_color(accent)
                            .hover(move |s| s.bg(hover))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.open_blame(Some(path_prev.clone()), Some(prev.clone()), cx);
                            }))
                            .child(prior_lbl),
                    )
                })
                .child(
                    div()
                        .id("bl-close")
                        .debug_selector(|| "bl-close".to_string())
                        .px(px(6.0))
                        .py(px(1.5))
                        .rounded(px(3.0))
                        .cursor_pointer()
                        .text_xs()
                        .text_color(muted)
                        .hover(move |s| s.bg(hover).text_color(fg))
                        .on_click(cx.listener(|this, _, _, cx| this.close_special_view(cx)))
                        .child(cat.t("common.close").to_string()),
                ),
        );

    let files_sidebar = sidebar::render_blame_sidebar(app, &path, &tracked_files, &p, &cat, cx);
    let top_commit_bar = commit_bar::render_blame_commit_bar(
        app,
        &path,
        revision.as_deref(),
        &file_commits,
        &p,
        &cat,
        cx,
    );
    let lines_body = lines::render_blame_lines(
        app,
        &path,
        revision.as_deref(),
        lines.clone(),
        file_commits.clone(),
        &p,
        &cat,
        cx,
    );
    let bottom_hist = line_history::render_blame_line_history(
        &path,
        &lines,
        selected_line,
        &file_commits,
        &p,
        &cat,
        cx,
    );

    let doc_header = render_pane_tab_header(
        vec![PaneTabSpec {
            id: "blame-doc-tab",
            label: cat.t("pane.document").to_string(),
            active: true,
            on_select: None,
            on_close: None,
        }],
        true,
        (!path.is_empty()).then(|| {
            div()
                .text_xs()
                .text_color(muted)
                .child(format!(
                    "{path}{}",
                    revision
                        .as_deref()
                        .map(|r| format!("@{}", pathfinder_core::truncate_chars(r, 8)))
                        .unwrap_or_default()
                ))
                .into_any_element()
        }),
        &p,
        cx,
    );

    let right_panel = div()
        .size_full()
        .flex()
        .flex_col()
        .overflow_hidden()
        .child(doc_header)
        .when(has_path, |el| el.child(top_commit_bar))
        .child(div().flex_1().w_full().overflow_hidden().child(lines_body))
        .when(has_path && !lines.is_empty(), |el| el.child(bottom_hist));

    div()
        .size_full()
        .flex()
        .flex_col()
        .bg(bg)
        .child(menu_strip)
        .child(
            div().flex_1().w_full().overflow_hidden().child(
                h_resizable("blame-split")
                    .child(
                        resizable_panel()
                            .size(px(235.0))
                            .size_range(px(150.0)..px(460.0))
                            .child(files_sidebar),
                    )
                    .child(resizable_panel().child(right_panel)),
            ),
        )
}
