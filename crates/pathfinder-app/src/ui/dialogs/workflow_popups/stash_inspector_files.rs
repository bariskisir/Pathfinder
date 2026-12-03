use crate::state::{ActiveModal, PathFinderApp, SplitFocusArea};
use crate::theme_bridge::color_to_hsla;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, MouseButton, ParentElement, ScrollHandle,
    SharedString, StatefulInteractiveElement, Styled, div, point, px,
};
use pathfinder_core::PathFinderPalette;
use pathfinder_git::FileDiff;

#[allow(clippy::too_many_arguments)]
pub(super) fn render_stash_files_list(
    selector: &str,
    message: &str,
    diffs: &[FileDiff],
    active_idx: usize,
    is_focused: bool,
    files_scroll: ScrollHandle,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let sel_bg = color_to_hsla(p.list_active_selection_bg);
    let sel_fg = color_to_hsla(p.list_active_selection_fg);
    let hover = color_to_hsla(p.list_hover_bg);

    let mut flist = div()
        .id("si-files")
        .debug_selector(|| "si-files".to_string())
        .size_full()
        .overflow_y_scroll()
        .track_scroll(&files_scroll)
        .p(px(4.0))
        .pr(px(12.0))
        .flex()
        .flex_col()
        .gap(px(2.0))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, w, cx| {
                this.commit_inspector_focus = SplitFocusArea::List;
                w.focus(&this.modal_focus_handle, cx);
                cx.notify();
            }),
        );

    for (i, fd) in diffs.iter().enumerate() {
        let on = i == active_idx;
        let badge = if fd.is_new_file {
            "A"
        } else if fd.is_deleted_file {
            "D"
        } else {
            "M"
        };
        let (sel_c, msg_c) = (selector.to_string(), message.to_string());
        flist = flist.child(
            div()
                .id(SharedString::from(format!("si-f-{i}")))
                .debug_selector(move || format!("si-f-{i}"))
                .px(px(6.0))
                .py(px(3.0))
                .rounded(px(3.0))
                .cursor_pointer()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(6.0))
                .text_xs()
                .bg(if on {
                    sel_bg
                } else {
                    gpui_kit::transparent_black()
                })
                .text_color(if on { sel_fg } else { fg })
                .hover(move |s| if on { s.bg(sel_bg) } else { s.bg(hover) })
                .on_click(cx.listener(move |this, _, w, cx| {
                    this.commit_inspector_focus = SplitFocusArea::List;
                    w.focus(&this.modal_focus_handle, cx);
                    this.modal = ActiveModal::StashInspector {
                        selector: sel_c.clone(),
                        message: msg_c.clone(),
                        selected_file_idx: i,
                    };
                    if let Some(tab) = this.active_tab() {
                        tab.commit_diff_scroll_handle
                            .base_handle()
                            .set_offset(point(px(0.0), px(0.0)));
                    }
                    cx.notify();
                }))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .flex()
                        .items_center()
                        .gap(px(5.0))
                        .child(
                            div()
                                .w(px(14.0))
                                .font_weight(gpui_kit::FontWeight::BOLD)
                                .text_color(if on { sel_fg } else { accent })
                                .child(badge),
                        )
                        .child(fd.display_path().to_string()),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .text_color(if on { sel_fg } else { muted })
                        .child(format!("+{} -{}", fd.additions, fd.deletions)),
                ),
        );
    }

    div()
        .id("si-files-wrap")
        .relative()
        .w(px(300.0))
        .flex_shrink_0()
        .h_full()
        .overflow_hidden()
        .rounded(px(3.0))
        .border_1()
        .border_color(if is_focused {
            color_to_hsla(p.focus_border)
        } else {
            border
        })
        .child(flist)
        .vertical_scrollbar(&files_scroll)
}
