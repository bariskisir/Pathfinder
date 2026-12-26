use super::files_diff::render_diff_pane;
use crate::foundation::PathFinderPalette;
use crate::git::FileChangeKind;
use crate::review::PullRequestDetail;
use crate::state::{ActiveSpecialView, PathFinderApp, ReviewBoardState};
use crate::theme_bridge::color_to_hsla;
use crate::ui::format::file_state_icon_name;
use crate::ui::working_tree::change_color;
use gpui_kit::component::Icon;
use gpui_kit::component::resizable::{h_resizable, resizable_panel};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString, StatefulInteractiveElement, Styled,
    div, prelude::FluentBuilder as _, px,
};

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
    let bg = color_to_hsla(p.editor_bg);
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let side_bg = color_to_hsla(p.sidebar_bg);
    let sel_bg = color_to_hsla(p.list_active_selection_bg);
    let sel_fg = color_to_hsla(p.list_active_selection_fg);
    let hover = color_to_hsla(p.list_hover_bg);
    let accent = color_to_hsla(p.accent_blue);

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
    let mut files_list = div()
        .id("rb-files-scroll")
        .size_full()
        .overflow_y_scroll()
        .track_scroll(&files_scroll)
        .bg(bg)
        .flex()
        .flex_col();

    for (idx, file) in detail.files.iter().enumerate() {
        let on = idx == sel_idx;
        let kind = pr_file_change_kind(&file.status);
        let state_col = change_color(kind, &p);
        let (fname, rel_dir) = match file.filename.rsplit_once('/') {
            Some((dir, name)) => (name.to_string(), dir.to_string()),
            None => (file.filename.clone(), String::new()),
        };
        let comments_n =
            detail.review_comments.iter().filter(|c| c.path.as_deref() == Some(file.filename.as_str())).count();

        files_list = files_list.child(
            div()
                .id(SharedString::from(format!("rb-file-{idx}")))
                .debug_selector(move || format!("rb-file-{idx}"))
                .h(px(20.0))
                .flex_shrink_0()
                .w_full()
                .pl(px(8.0))
                .pr(px(14.0))
                .cursor_pointer()
                .bg(if on { sel_bg } else { bg })
                .text_color(if on { sel_fg } else { fg })
                .hover(move |s| if on { s.bg(sel_bg) } else { s.bg(hover) })
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(tab) = this.active_tab_mut()
                        && let ActiveSpecialView::ReviewBoard(st) = &mut tab.special_view
                    {
                        st.selected_file_idx = idx;
                        st.inline_draft = None;
                    }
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
                        .child(div().flex_1().min_w(px(0.0)).overflow_hidden().whitespace_nowrap().child(fname)),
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

    let selected_file = detail.files[sel_idx].clone();
    let diff_pane = render_diff_pane(app, state, detail, &selected_file, &p, cx);
    let left_wrap = build_left_files_panel(&p, col_header, files_list, &files_scroll);

    h_resizable("rb-files-split")
        .child(resizable_panel().size(px(360.0)).child(left_wrap))
        .child(resizable_panel().child(diff_pane))
        .into_any_element()
}

fn build_left_files_panel(
    p: &PathFinderPalette,
    col_header: impl IntoElement,
    files_list: impl IntoElement,
    files_scroll: &gpui_kit::ScrollHandle,
) -> gpui_kit::AnyElement {
    let border = color_to_hsla(p.border);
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
                .relative()
                .flex_1()
                .min_h(px(0.0))
                .w_full()
                .overflow_hidden()
                .child(files_list)
                .vertical_scrollbar(files_scroll),
        )
        .into_any_element()
}
