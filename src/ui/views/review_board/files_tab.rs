use super::files_diff::render_diff_pane;
use crate::foundation::PathFinderPalette;
use crate::git::FileChangeKind;
use crate::review::PullRequestDetail;
use crate::state::{ActiveSpecialView, PathFinderApp, ReviewBoardState, SplitFocusArea};
use crate::theme_bridge::color_to_hsla;
use crate::ui::format::file_state_icon_name;
use crate::ui::working_tree::change_color;
use gpui_kit::component::resizable::{h_resizable, resizable_panel};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{Icon, VirtualListScrollHandle, v_virtual_list};
use gpui_kit::{
    Context, InteractiveElement, IntoElement, MouseButton, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, point, prelude::FluentBuilder as _, px, size,
};
use std::rc::Rc;

const REVIEW_FILE_ROW_HEIGHT: f32 = 20.0;

fn pr_file_change_kind(status: &str) -> FileChangeKind {
    match status {
        "added" => FileChangeKind::Added,
        "removed" => FileChangeKind::Deleted,
        "renamed" => FileChangeKind::Renamed,
        "copied" => FileChangeKind::Copied,
        _ => FileChangeKind::Modified,
    }
}

pub(super) fn render(
    app: &mut PathFinderApp,
    state: &ReviewBoardState,
    detail: &PullRequestDetail,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let p = app.palette.clone();
    let cat = app.catalog.clone();
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let side_bg = color_to_hsla(p.sidebar_bg);

    if detail.files.is_empty() {
        return div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .text_xs()
            .text_color(muted)
            .child(cat.t("review.no_files_changed").to_string())
            .into_any_element();
    }

    let sel_idx = state.selected_file_idx.min(detail.files.len() - 1);
    let col_header = div()
        .h(px(21.0))
        .w_full()
        .pl(px(8.0))
        .pr(px(14.0))
        .flex()
        .items_center()
        .gap(px(7.0))
        .bg(side_bg)
        .border_b_1()
        .border_color(border)
        .text_xs()
        .text_color(muted)
        .child(
            div()
                .w(px(160.0))
                .flex_shrink_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .child(cat.t("files.col_name").to_string()),
        )
        .child(
            div()
                .w(px(74.0))
                .flex_shrink_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .child(cat.t("files.col_modification").to_string()),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .overflow_hidden()
                .whitespace_nowrap()
                .child(cat.t("files.col_relative_dir").to_string()),
        );

    let files_scroll = app.review_ui.files_scroll.clone();
    let files_rc = Rc::new(detail.files.clone());
    let comment_counts: Rc<Vec<usize>> = Rc::new(
        detail
            .files
            .iter()
            .map(|f| {
                detail.review_comments.iter().filter(|c| c.path.as_deref() == Some(f.filename.as_str())).count()
            })
            .collect(),
    );
    let row_sizes = Rc::new(vec![size(px(0.0), px(REVIEW_FILE_ROW_HEIGHT)); files_rc.len()]);
    let files_list = v_virtual_list(cx.entity(), "rb-files-vlist", row_sizes, move |this, range, _window, cx| {
        let p = this.palette.clone();
        let bg = color_to_hsla(p.editor_bg);
        let fg = color_to_hsla(p.editor_fg);
        let muted = color_to_hsla(p.muted_fg);
        let sel_bg = color_to_hsla(p.list_active_selection_bg);
        let sel_fg = color_to_hsla(p.list_active_selection_fg);
        let hover = color_to_hsla(p.list_hover_bg);
        let accent = color_to_hsla(p.accent_blue);
        let cur_idx = this
            .active_tab()
            .and_then(|t| match &t.special_view {
                ActiveSpecialView::ReviewBoard(st) => Some(st.selected_file_idx.min(files_rc.len() - 1)),
                _ => None,
            })
            .unwrap_or(sel_idx);
        let end = range.end.min(files_rc.len());
        let mut out = Vec::with_capacity(end.saturating_sub(range.start));
        for (idx, file) in files_rc.iter().enumerate().take(end).skip(range.start) {
            let on = idx == cur_idx;
            let kind = pr_file_change_kind(&file.status);
            let state_col = change_color(kind, &p);
            let (fname, rel_dir) = match file.filename.rsplit_once('/') {
                Some((dir, name)) => (name.to_string(), dir.to_string()),
                None => (file.filename.clone(), String::new()),
            };
            let comments_n = comment_counts[idx];
            out.push(
                div()
                    .id(SharedString::from(format!("rb-file-{idx}")))
                    .debug_selector(move || format!("rb-file-{idx}"))
                    .h(px(REVIEW_FILE_ROW_HEIGHT))
                    .w_full()
                    .pl(px(8.0))
                    .pr(px(14.0))
                    .cursor_pointer()
                    .bg(if on { sel_bg } else { bg })
                    .text_color(if on { sel_fg } else { fg })
                    .hover(move |s| if on { s.bg(sel_bg) } else { s.bg(hover) })
                    .on_click(cx.listener(move |this, _, w, cx| {
                        this.special_view_focus = SplitFocusArea::Code;
                        this.focus_special_view_root(w, cx);
                        if let Some(tab) = this.active_tab_mut()
                            && let ActiveSpecialView::ReviewBoard(st) = &mut tab.special_view
                        {
                            st.selected_file_idx = idx;
                            st.inline_draft = None;
                        }
                        this.review_ui.diff_vlist_scroll.base_handle().set_offset(point(px(0.0), px(0.0)));
                        cx.notify();
                    }))
                    .flex()
                    .items_center()
                    .gap(px(7.0))
                    .text_xs()
                    .child(
                        div()
                            .w(px(160.0))
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .gap(px(5.0))
                            .overflow_hidden()
                            .child(Icon::new(file_state_icon_name(kind)).size(px(12.0)).text_color(if on {
                                sel_fg
                            } else {
                                state_col
                            }))
                            .child(
                                div().flex_1().min_w(px(0.0)).overflow_hidden().whitespace_nowrap().child(fname),
                            ),
                    )
                    .child(
                        div()
                            .w(px(74.0))
                            .flex_shrink_0()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_color(if on { sel_fg } else { state_col })
                            .child(kind.label()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.0))
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_color(if on { sel_fg } else { muted })
                            .child(rel_dir),
                    )
                    .when(comments_n > 0, |el| {
                        el.child(
                            div()
                                .flex_shrink_0()
                                .text_color(if on { sel_fg } else { accent })
                                .child(format!("[{comments_n}]")),
                        )
                    })
                    .child(
                        div()
                            .flex_shrink_0()
                            .text_color(if on { sel_fg } else { muted })
                            .child(format!("+{} -{}", file.additions, file.deletions)),
                    ),
            );
        }
        out
    })
    .track_scroll(&files_scroll);

    let selected_file = detail.files[sel_idx].clone();
    let diff_pane = render_diff_pane(app, state, detail, &selected_file, &p, cx);
    let left_wrap = build_left_files_panel(&p, col_header, files_list, &files_scroll, cx);

    h_resizable("rb-files-split")
        .child(resizable_panel().size(px(360.0)).child(left_wrap))
        .child(resizable_panel().child(diff_pane))
        .into_any_element()
}

fn build_left_files_panel(
    p: &PathFinderPalette,
    col_header: impl IntoElement,
    files_list: impl IntoElement,
    files_scroll: &VirtualListScrollHandle,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let border = color_to_hsla(p.border);
    let bg = color_to_hsla(p.editor_bg);
    div()
        .id("rb-files-wrap")
        .size_full()
        .flex()
        .flex_col()
        .border_r_1()
        .border_color(border)
        .child(col_header)
        .child(
            div()
                .id("rb-files-scroll")
                .debug_selector(|| "rb-files-scroll".to_string())
                .relative()
                .flex_1()
                .min_h(px(0.0))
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
                .child(files_list)
                .vertical_scrollbar(files_scroll),
        )
        .into_any_element()
}
