use crate::foundation::PathFinderPalette;
use crate::git::FileDiff;
use crate::state::{ActiveModal, PathFinderApp, SplitFocusArea};
use crate::theme_bridge::color_to_hsla;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{VirtualListScrollHandle, v_virtual_list};
use gpui_kit::{
    AnyElement, Context, InteractiveElement, IntoElement, MouseButton, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, point, px, size,
};
use std::rc::Rc;

const STASH_FILE_ROW_HEIGHT: f32 = 22.0;

#[allow(clippy::too_many_arguments)]
pub(super) fn render_stash_files_list(
    selector: &str,
    message: &str,
    diffs: Rc<Vec<FileDiff>>,
    active_idx: usize,
    is_focused: bool,
    files_scroll: VirtualListScrollHandle,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let border = color_to_hsla(p.border);

    let body: AnyElement = if diffs.is_empty() {
        div().size_full().into_any_element()
    } else {
        let sel_owned = selector.to_string();
        let msg_owned = message.to_string();
        let row_sizes = Rc::new(vec![size(px(0.0), px(STASH_FILE_ROW_HEIGHT)); diffs.len()]);
        v_virtual_list(cx.entity(), "si-files-vlist", row_sizes, move |this, range, _window, cx| {
            let p = this.palette.clone();
            let fg = color_to_hsla(p.editor_fg);
            let muted = color_to_hsla(p.muted_fg);
            let accent = color_to_hsla(p.accent_blue);
            let sel_bg = color_to_hsla(p.list_active_selection_bg);
            let sel_fg = color_to_hsla(p.list_active_selection_fg);
            let hover = color_to_hsla(p.list_hover_bg);
            let cur_idx = match &this.modal {
                ActiveModal::StashInspector { selected_file_idx, .. } => {
                    (*selected_file_idx).min(diffs.len().saturating_sub(1))
                }
                _ => active_idx,
            };
            let show_full = this.ci_show_file_paths;
            let end = range.end.min(diffs.len());
            let mut out = Vec::with_capacity(end.saturating_sub(range.start));
            for (i, fd) in diffs.iter().enumerate().take(end).skip(range.start) {
                let on = i == cur_idx;
                let badge = if fd.is_new_file {
                    "A"
                } else if fd.is_deleted_file {
                    "D"
                } else {
                    "M"
                };
                let (sel_c, msg_c) = (sel_owned.clone(), msg_owned.clone());
                let full_path = fd.display_path().to_string();
                let fp_tip = full_path.clone();
                let display_label = if show_full {
                    full_path.clone()
                } else {
                    full_path.rsplit('/').next().unwrap_or(&full_path).to_string()
                };
                out.push(
                    div()
                        .id(SharedString::from(format!("si-f-{i}")))
                        .debug_selector(move || format!("si-f-{i}"))
                        .h(px(STASH_FILE_ROW_HEIGHT))
                        .w_full()
                        .pl(px(6.0))
                        .pr(px(14.0))
                        .rounded(px(3.0))
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(6.0))
                        .text_xs()
                        .bg(if on { sel_bg } else { gpui_kit::transparent_black() })
                        .text_color(if on { sel_fg } else { fg })
                        .hover(move |s| if on { s.bg(sel_bg) } else { s.bg(hover) })
                        .tooltip(move |window, cx| Tooltip::new(fp_tip.clone()).build(window, cx))
                        .on_click(cx.listener(move |this, _, w, cx| {
                            this.commit_inspector_focus = SplitFocusArea::List;
                            w.focus(&this.modal_focus_handle, cx);
                            this.modal = ActiveModal::StashInspector {
                                selector: sel_c.clone(),
                                message: msg_c.clone(),
                                selected_file_idx: i,
                            };
                            if let Some(tab) = this.active_tab() {
                                tab.commit_diff_scroll_handle.base_handle().set_offset(point(px(0.0), px(0.0)));
                            }
                            cx.notify();
                        }))
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.0))
                                .flex()
                                .items_center()
                                .gap(px(5.0))
                                .overflow_hidden()
                                .child(
                                    div()
                                        .w(px(14.0))
                                        .flex_shrink_0()
                                        .font_weight(gpui_kit::FontWeight::BOLD)
                                        .text_color(if on { sel_fg } else { accent })
                                        .child(badge),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w(px(0.0))
                                        .overflow_hidden()
                                        .whitespace_nowrap()
                                        .child(display_label),
                                ),
                        )
                        .child(
                            div()
                                .flex_shrink_0()
                                .text_color(if on { sel_fg } else { muted })
                                .child(format!("+{} -{}", fd.additions, fd.deletions)),
                        ),
                );
            }
            out
        })
        .track_scroll(&files_scroll)
        .into_any_element()
    };

    div()
        .id("si-files")
        .debug_selector(|| "si-files".to_string())
        .relative()
        .size_full()
        .min_h(px(0.0))
        .overflow_hidden()
        .rounded(px(3.0))
        .border_1()
        .border_color(if is_focused { color_to_hsla(p.focus_border) } else { border })
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, w, cx| {
                this.commit_inspector_focus = SplitFocusArea::List;
                w.focus(&this.modal_focus_handle, cx);
                cx.notify();
            }),
        )
        .child(body)
        .vertical_scrollbar(&files_scroll)
}
