use super::row::{BLAME_LINE_ROW_HEIGHT, render_blame_row};
use crate::state::{ActiveSpecialView, BlameHighlightMode, PathFinderApp, SplitFocusArea};
use crate::theme_bridge::color_to_hsla;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::v_virtual_list;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, MouseButton, ParentElement, Styled, div, px, size,
};
use pathfinder_core::{Catalog, PathFinderPalette};
use pathfinder_git::{BlameLine, CommitEntry};
use std::rc::Rc;

#[allow(clippy::too_many_arguments)]
pub(super) fn render_blame_lines(
    app: &PathFinderApp,
    path: &str,
    revision: Option<&str>,
    lines: Rc<Vec<BlameLine>>,
    file_commits: Rc<Vec<CommitEntry>>,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let bg = color_to_hsla(p.editor_bg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);

    let lines_scroll_handle = app.blame_lines_scroll_handle.clone();
    let lines_count = lines.len();
    if path.is_empty() || lines_count == 0 {
        return div()
            .size_full()
            .p(px(16.0))
            .text_xs()
            .text_color(muted)
            .child(if path.is_empty() {
                cat.t("blame.select_file_hint").to_string()
            } else {
                cat.t("blame.no_lines").to_string()
            })
            .into_any_element();
    }

    let l_sizes = Rc::new(vec![size(px(0.0), px(BLAME_LINE_ROW_HEIGHT)); lines_count]);
    let col_commit = cat.t("log.col_commit").to_string();
    let col_author = cat.t("log.col_author").to_string();
    let col_date = cat.t("log.col_date").to_string();
    let path_hdr = path.to_string();
    let path_for_syntax = path.to_string();
    let target_commit_opt = revision
        .map(ToString::to_string)
        .or_else(|| file_commits.first().map(|c| c.hash.clone()));
    let target_ts_opt = target_commit_opt.as_deref().and_then(|rev| {
        file_commits
            .iter()
            .find(|c| c.hash == rev || c.hash.starts_with(rev))
            .map(|c| c.author_timestamp)
    });

    let lines_vlist = v_virtual_list(
        cx.entity(),
        "blame-lines-vlist",
        l_sizes,
        move |this, range, _window, cx| {
            let p = this.palette.clone();
            let sel_idx = this.active_tab().and_then(|t| match &t.special_view {
                ActiveSpecialView::Blame { selected_line, .. } => *selected_line,
                _ => None,
            });
            let hl_mode = this.blame_highlight_mode;
            let sel_hash = sel_idx.and_then(|i| lines.get(i).map(|l| l.commit_hash.as_str()));
            let end = range.end.min(lines.len());
            let mut out = Vec::with_capacity(end.saturating_sub(range.start));
            for idx in range.start..end {
                let line_ref = &lines[idx];
                let is_hl = match hl_mode {
                    BlameHighlightMode::Off => false,
                    BlameHighlightMode::Commit => {
                        sel_hash.or(target_commit_opt.as_deref()).is_some_and(|h| {
                            line_ref.commit_hash == h || line_ref.commit_hash.starts_with(h)
                        })
                    }
                    BlameHighlightMode::ChangesSince => {
                        target_ts_opt.is_some_and(|ts| line_ref.author_time >= ts)
                    }
                };
                out.push(render_blame_row(
                    &lines,
                    idx,
                    sel_idx == Some(idx),
                    is_hl,
                    &path_for_syntax,
                    &p,
                    cx,
                ));
            }
            out
        },
    )
    .track_scroll(&lines_scroll_handle);

    let lines_header = div()
        .h(px(22.0))
        .w_full()
        .pl(px(8.0))
        .pr(px(14.0))
        .flex()
        .items_center()
        .gap(px(6.0))
        .bg(color_to_hsla(p.sidebar_bg))
        .border_b_1()
        .border_color(border)
        .text_xs()
        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
        .text_color(muted)
        .child(div().w(px(58.0)).flex_shrink_0().child(col_commit))
        .child(
            div()
                .w(px(28.0))
                .flex_shrink_0()
                .text_center()
                .child(col_author.chars().take(2).collect::<String>()),
        )
        .child(
            div()
                .w(px(34.0))
                .flex_shrink_0()
                .pr(px(6.0))
                .border_r_1()
                .border_color(border)
                .text_right()
                .child(col_date.chars().take(3).collect::<String>()),
        )
        .child(div().w(px(38.0)).flex_shrink_0().text_right().child("#"))
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .overflow_hidden()
                .whitespace_nowrap()
                .child(path_hdr),
        );

    div()
        .size_full()
        .flex()
        .flex_col()
        .bg(bg)
        .child(lines_header)
        .child(
            div()
                .id("blame-lines-container")
                .relative()
                .flex_1()
                .w_full()
                .overflow_hidden()
                .bg(bg)
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, w, cx| {
                        this.special_view_focus = SplitFocusArea::Code;
                        this.focus_special_view_root(w, cx);
                    }),
                )
                .child(lines_vlist)
                .vertical_scrollbar(&lines_scroll_handle),
        )
        .into_any_element()
}
