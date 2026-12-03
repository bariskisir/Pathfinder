use crate::state::{ActiveModal, PathFinderApp, SplitFocusArea};
use crate::theme_bridge::color_to_hsla;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, MouseButton, ParentElement, ScrollHandle,
    SharedString, StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::{Catalog, PathFinderPalette};
use pathfinder_git::CommitFileChange;

#[allow(clippy::too_many_arguments)]
pub(super) fn render_files_list(
    hash: &str,
    files: &[CommitFileChange],
    selected_file_idx: usize,
    is_focused: bool,
    scroll_handle: ScrollHandle,
    p: &PathFinderPalette,
    cat: &Catalog,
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
        .id("ci-files")
        .debug_selector(|| "ci-files".to_string())
        .size_full()
        .overflow_y_scroll()
        .track_scroll(&scroll_handle)
        .p(px(4.0))
        .pr(px(12.0))
        .flex()
        .flex_col()
        .gap(px(2.0))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, window, cx| {
                this.commit_inspector_focus = SplitFocusArea::List;
                window.focus(&this.modal_focus_handle, cx);
                cx.notify();
            }),
        );
    const MAX_RENDERED_FILES: usize = 500;
    for (i, f) in files.iter().take(MAX_RENDERED_FILES).enumerate() {
        let on = i == selected_file_idx;
        let h_sel = hash.to_string();
        flist = flist.child(
            div()
                .id(SharedString::from(format!("ci-f-{i}")))
                .debug_selector(move || format!("ci-f-{i}"))
                .px(px(6.0))
                .py(px(3.0))
                .rounded(px(3.0))
                .cursor_pointer()
                .flex()
                .items_center()
                .gap(px(5.0))
                .text_xs()
                .bg(if on {
                    sel_bg
                } else {
                    gpui_kit::transparent_black()
                })
                .text_color(if on { sel_fg } else { fg })
                .hover(move |s| if on { s.bg(sel_bg) } else { s.bg(hover) })
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.commit_inspector_focus = SplitFocusArea::List;
                    window.focus(&this.modal_focus_handle, cx);
                    this.modal = ActiveModal::CommitInspector {
                        hash: h_sel.clone(),
                        selected_file_idx: i,
                    };
                    if let Some(tab) = this.active_tab() {
                        tab.commit_diff_scroll_handle
                            .base_handle()
                            .set_offset(gpui_kit::point(px(0.0), px(0.0)));
                    }
                    this.select_commit_file_async(i, cx);
                }))
                .child(
                    div()
                        .w(px(14.0))
                        .font_weight(gpui_kit::FontWeight::BOLD)
                        .text_color(if on { sel_fg } else { accent })
                        .child(f.status.short_badge()),
                )
                .child(f.path.clone()),
        );
    }
    if files.len() > MAX_RENDERED_FILES {
        let shown_s = MAX_RENDERED_FILES.to_string();
        let total_s = files.len().to_string();
        flist = flist.child(
            div()
                .px(px(6.0))
                .py(px(4.0))
                .text_xs()
                .text_color(muted)
                .child(cat.tf(
                    "log.files_truncated",
                    &[("shown", &shown_s), ("total", &total_s)],
                )),
        );
    }
    div()
        .id("ci-files-wrap")
        .relative()
        .w(px(280.0))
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
        .vertical_scrollbar(&scroll_handle)
}
