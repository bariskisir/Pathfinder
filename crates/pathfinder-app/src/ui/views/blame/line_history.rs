use super::meta::is_uncommitted_hash;
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::format::{author_initials, format_compact_age};
use crate::ui::working_tree::{PaneTabSpec, render_pane_tab_header};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    ClickEvent, Context, Hsla, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::{Catalog, PathFinderPalette};
use pathfinder_git::{BlameLine, CommitEntry};

type HistClickCb = Box<dyn Fn(&mut PathFinderApp, &ClickEvent, &mut Context<PathFinderApp>)>;

fn render_hist_row(
    id: &'static str,
    cols: [String; 4],
    colors: [Hsla; 4],
    border: Hsla,
    on_click: Option<HistClickCb>,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let [hash, initials, age, text] = cols;
    let [hash_col, text_col, muted, hover] = colors;
    let mut row = div()
        .id(SharedString::from(id))
        .debug_selector(move || id.to_string())
        .h(px(21.0))
        .w_full()
        .px(px(8.0))
        .flex()
        .items_center()
        .gap(px(6.0));
    if let Some(cb) = on_click {
        row = row
            .cursor_pointer()
            .hover(move |s| s.bg(hover))
            .on_click(cx.listener(move |this, evt: &ClickEvent, _, cx| cb(this, evt, cx)));
    }
    row.child(
        div()
            .w(px(58.0))
            .flex_shrink_0()
            .text_color(hash_col)
            .child(hash),
    )
    .child(
        div()
            .w(px(28.0))
            .flex_shrink_0()
            .text_center()
            .text_color(muted)
            .child(initials),
    )
    .child(
        div()
            .w(px(34.0))
            .h_full()
            .flex()
            .items_center()
            .justify_end()
            .flex_shrink_0()
            .pr(px(6.0))
            .border_r_1()
            .border_color(border)
            .text_color(muted)
            .child(age),
    )
    .child(
        div()
            .flex_1()
            .min_w(px(0.0))
            .overflow_hidden()
            .whitespace_nowrap()
            .text_color(text_col)
            .child(text),
    )
    .into_any_element()
}

/// Bottom `History of current line` panel in Blame view matching Screenshot 185:
/// aligned compact gutter (`<short_sha> <initials> <age> | <content>`) ending with
/// `? ? ? <repository creation>`.
pub(super) fn render_blame_line_history(
    path: &str,
    lines: &[BlameLine],
    selected_line: Option<usize>,
    file_commits: &[CommitEntry],
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let bg = color_to_hsla(p.editor_bg);
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let hover = color_to_hsla(p.list_hover_bg);

    let mut body = div()
        .id("blame-line-history-scroll")
        .flex_1()
        .w_full()
        .overflow_y_scrollbar()
        .bg(bg)
        .flex()
        .flex_col()
        .font_family("Consolas")
        .text_xs();

    if let Some(line) = selected_line.and_then(|i| lines.get(i)) {
        let is_uncomm = is_uncommitted_hash(&line.commit_hash);
        let (cur_hash, cur_path) = (line.commit_hash.clone(), path.to_string());
        body = body.child(render_hist_row(
            "blame-line-hist-cur",
            [
                line.short_hash.clone(),
                author_initials(&line.author),
                format_compact_age(line.author_time),
                line.content.clone(),
            ],
            [accent, fg, muted, hover],
            border,
            Some(Box::new(move |this, evt, cx| {
                if !is_uncomm {
                    if evt.click_count() >= 2 {
                        this.inspect_commit_popup(cur_hash.clone(), cx);
                    } else {
                        this.open_blame(Some(cur_path.clone()), Some(cur_hash.clone()), cx);
                    }
                }
            })),
            cx,
        ));

        if let Some(prev) = &line.previous_commit {
            let (prev_hash, prev_path) = (prev.clone(), path.to_string());
            let short = pathfinder_core::truncate_chars(prev, 7);
            let m = file_commits
                .iter()
                .find(|c| c.hash == *prev || c.hash.starts_with(short));
            body = body.child(render_hist_row(
                "blame-line-hist-prev",
                [
                    short.to_string(),
                    m.map(|c| author_initials(&c.author_name))
                        .unwrap_or_default(),
                    m.map(|c| format_compact_age(c.author_timestamp))
                        .unwrap_or_default(),
                    m.map(|c| c.subject.clone())
                        .unwrap_or_else(|| cat.tf("blame.prior_rev", &[("rev", short)])),
                ],
                [accent, muted, muted, hover],
                border,
                Some(Box::new(move |this, _, cx| {
                    this.open_blame(Some(prev_path.clone()), Some(prev_hash.clone()), cx);
                })),
                cx,
            ));
        } else {
            body = body.child(render_hist_row(
                "blame-line-hist-root",
                [
                    "?".into(),
                    "?".into(),
                    "?".into(),
                    cat.t("blame.repo_creation").to_string(),
                ],
                [muted, muted, muted, hover],
                border,
                None,
                cx,
            ));
        }
    }

    let header = render_pane_tab_header(
        vec![PaneTabSpec {
            id: "blame-line-history-tab",
            label: cat.t("blame.line_history_title").to_string(),
            active: true,
            on_select: None,
            on_close: None,
        }],
        false,
        None,
        p,
        cx,
    );

    div()
        .id("blame-line-history")
        .debug_selector(|| "blame-line-history".to_string())
        .h(px(100.0))
        .w_full()
        .flex_shrink_0()
        .border_t_1()
        .border_color(border)
        .flex()
        .flex_col()
        .child(header)
        .child(body)
        .into_any_element()
}
