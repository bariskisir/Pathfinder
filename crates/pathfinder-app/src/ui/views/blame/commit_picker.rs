use super::meta::format_blame_date;
use crate::state::{BlameHighlightMode, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::{Catalog, PathFinderPalette};
use pathfinder_git::CommitEntry;

pub(super) fn render_blame_highlight_row(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let widget = color_to_hsla(p.widget_bg);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);
    let hl_mode = app.blame_highlight_mode;

    let hl_btn = |id: &'static str,
                  lbl: String,
                  mode: BlameHighlightMode,
                  cx: &mut Context<PathFinderApp>| {
        let on = hl_mode == mode;
        div()
            .id(id)
            .debug_selector(move || id.to_string())
            .px(px(7.0))
            .py(px(1.5))
            .rounded(px(3.0))
            .cursor_pointer()
            .bg(if on { accent } else { widget })
            .text_color(if on { accent_fg } else { fg })
            .on_click(cx.listener(move |this, _, _, cx| {
                this.blame_highlight_mode = mode;
                cx.notify();
            }))
            .child(lbl)
    };

    div()
        .h(px(24.0))
        .w_full()
        .px(px(8.0))
        .pb(px(3.0))
        .flex()
        .items_center()
        .gap(px(5.0))
        .text_xs()
        .child(
            div()
                .text_color(muted)
                .child(cat.t("blame.highlight").to_string()),
        )
        .child(hl_btn(
            "blame-hl-off",
            cat.t("blame.highlight_off").to_string(),
            BlameHighlightMode::Off,
            cx,
        ))
        .child(hl_btn(
            "blame-hl-commit",
            cat.t("blame.highlight_commit").to_string(),
            BlameHighlightMode::Commit,
            cx,
        ))
        .child(hl_btn(
            "blame-hl-since",
            cat.t("blame.highlight_since").to_string(),
            BlameHighlightMode::ChangesSince,
            cx,
        ))
        .into_any_element()
}

pub(super) fn render_blame_commit_dropdown(
    path: &str,
    revision: Option<&str>,
    active_idx: Option<usize>,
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
    let sel_bg = color_to_hsla(p.list_active_selection_bg);
    let sel_fg = color_to_hsla(p.list_active_selection_fg);
    let hover = color_to_hsla(p.list_hover_bg);
    let path_latest = path.to_string();

    let mut list = div()
        .id("blame-commit-picker-list")
        .debug_selector(|| "blame-commit-picker-list".to_string())
        .max_h(px(210.0))
        .w_full()
        .overflow_y_scrollbar()
        .bg(bg)
        .border_t_1()
        .border_color(border)
        .flex()
        .flex_col()
        .text_xs()
        .child(
            div()
                .id("blame-commit-opt-latest")
                .debug_selector(|| "blame-commit-opt-latest".to_string())
                .h(px(22.0))
                .px(px(10.0))
                .flex()
                .items_center()
                .cursor_pointer()
                .bg(if revision.is_none() { sel_bg } else { bg })
                .text_color(if revision.is_none() { sel_fg } else { fg })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.open_blame(Some(path_latest.clone()), None, cx);
                }))
                .child(cat.t("blame.latest_revision").to_string()),
        );

    for (i, c) in file_commits.iter().enumerate() {
        let is_cur = active_idx == Some(i);
        let p_cl = path.to_string();
        let h_cl = c.hash.clone();
        let date = format_blame_date(c.author_timestamp);
        list = list.child(
            div()
                .id(SharedString::from(format!("blame-commit-opt-{i}")))
                .debug_selector(move || format!("blame-commit-opt-{i}"))
                .h(px(22.0))
                .px(px(10.0))
                .flex()
                .items_center()
                .gap(px(8.0))
                .cursor_pointer()
                .font_family("Consolas")
                .bg(if is_cur { sel_bg } else { bg })
                .text_color(if is_cur { sel_fg } else { fg })
                .hover(move |s| if is_cur { s.bg(sel_bg) } else { s.bg(hover) })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.open_blame(Some(p_cl.clone()), Some(h_cl.clone()), cx);
                }))
                .child(
                    div()
                        .w(px(76.0))
                        .flex_shrink_0()
                        .text_color(if is_cur { sel_fg } else { muted })
                        .child(date),
                )
                .child(
                    div()
                        .w(px(62.0))
                        .flex_shrink_0()
                        .text_color(if is_cur { sel_fg } else { accent })
                        .child(c.short_hash.clone()),
                )
                .child(
                    div()
                        .w(px(120.0))
                        .flex_shrink_0()
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_color(if is_cur { sel_fg } else { muted })
                        .child(c.author_name.clone()),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .child(c.subject.clone()),
                ),
        );
    }

    list.into_any_element()
}
