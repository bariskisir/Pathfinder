use crate::state::{PathFinderApp, SplitFocusArea};
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::{pill_btn, special_header};
use crate::ui::working_tree::render_diff_body;
use gpui_kit::component::resizable::{h_resizable, resizable_panel};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, MouseButton, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_git::{CommitEntry, DiffScope, FileDiff};
use std::collections::HashSet;

/// Dedicated File History (`git log --follow`) viewer with per-commit diff preview.
pub fn render_file_history_view(
    app: &mut PathFinderApp,
    path: String,
    commits: Vec<CommitEntry>,
    selected_idx: Option<usize>,
    selected_diffs: Vec<FileDiff>,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let p = app.palette.clone();
    let cat = app.catalog.clone();
    let title = cat.t("view.file_history_title").to_string();
    let bg = color_to_hsla(p.editor_bg);
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let accent = color_to_hsla(p.accent_blue);
    let sel_bg = color_to_hsla(p.list_active_selection_bg);
    let sel_fg = color_to_hsla(p.list_active_selection_fg);
    let hover = color_to_hsla(p.list_hover_bg);

    let path_blame = path.clone();
    let actions = div()
        .flex()
        .gap(px(6.0))
        .child(pill_btn(
            "fh-blame".into(),
            app.t("toolbar.blame").to_string(),
            color_to_hsla(p.widget_bg),
            fg,
            cx.listener(move |this, _, _, cx| this.open_blame(Some(path_blame.clone()), None, cx)),
        ))
        .child(pill_btn(
            "fh-close".into(),
            app.t("common.close").to_string(),
            color_to_hsla(p.widget_bg),
            muted,
            cx.listener(|this, _, _, cx| this.close_special_view(cx)),
        ))
        .into_any_element();

    let fh_scroll = app.fh_list_scroll.clone();
    let mut list = div()
        .id("fh-list-scroll")
        .size_full()
        .overflow_y_scroll()
        .track_scroll(&fh_scroll)
        .bg(color_to_hsla(p.sidebar_bg))
        .p(px(6.0))
        .pr(px(12.0))
        .flex()
        .flex_col()
        .gap(px(3.0))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, w, cx| {
                this.special_view_focus = SplitFocusArea::List;
                this.focus_special_view_root(w, cx);
            }),
        );

    for (idx, c) in commits.iter().enumerate() {
        let is_sel = selected_idx == Some(idx);
        let date = chrono::DateTime::from_timestamp(c.author_timestamp, 0)
            .map(|dt| dt.format("%Y-%m-%d").to_string())
            .unwrap_or_default();
        list = list.child(
            div()
                .id(SharedString::from(format!("fh-row-{idx}")))
                .px(px(8.0))
                .py(px(5.0))
                .rounded(px(4.0))
                .cursor_pointer()
                .text_xs()
                .bg(if is_sel {
                    sel_bg
                } else {
                    gpui_kit::transparent_black()
                })
                .text_color(if is_sel { sel_fg } else { fg })
                .hover(move |s| if is_sel { s.bg(sel_bg) } else { s.bg(hover) })
                .on_click(cx.listener(move |this, _, w, cx| {
                    this.special_view_focus = SplitFocusArea::List;
                    this.focus_special_view_root(w, cx);
                    this.select_file_history_commit(idx, cx);
                }))
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(
                    div()
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .child(c.subject.clone()),
                )
                .child(
                    div()
                        .flex()
                        .justify_between()
                        .text_color(if is_sel { sel_fg } else { muted })
                        .child(format!("{} · {}", c.author_name, date))
                        .child(
                            div()
                                .font_family("Consolas")
                                .text_color(if is_sel { sel_fg } else { accent })
                                .child(c.short_hash.clone()),
                        ),
                ),
        );
    }

    let empty = HashSet::new();
    let diff_scroll = app
        .active_tab()
        .map(|t| t.commit_diff_scroll_handle.clone())
        .unwrap_or_else(gpui_kit::component::VirtualListScrollHandle::new);
    let diff_view = render_diff_body(
        selected_diffs.first(),
        &DiffScope::WorkingTreeVsHead,
        app.settings.diff_mode,
        &empty,
        &p,
        &cat,
        false,
        diff_scroll,
        cx,
    );

    let diff_wrap = div()
        .id("fh-diff-wrap")
        .size_full()
        .flex()
        .flex_col()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, w, cx| {
                this.special_view_focus = SplitFocusArea::Code;
                this.focus_special_view_root(w, cx);
            }),
        )
        .child(diff_view);

    let count_s = commits.len().to_string();
    div()
        .size_full()
        .flex()
        .flex_col()
        .bg(bg)
        .child(special_header(
            format!(
                "{title} — {path} ({})",
                cat.tf("workflow.commits_loaded", &[("loaded", &count_s)])
            ),
            &p,
            actions,
        ))
        .child(
            div().flex_1().w_full().child(
                h_resizable("fh-split")
                    .child(
                        resizable_panel().size(px(340.0)).child(
                            div()
                                .id("fh-list-wrap")
                                .relative()
                                .size_full()
                                .overflow_hidden()
                                .child(list)
                                .vertical_scrollbar(&fh_scroll),
                        ),
                    )
                    .child(resizable_panel().child(diff_wrap)),
            ),
        )
}
