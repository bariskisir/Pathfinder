use crate::foundation::{Catalog, PathFinderPalette};
use crate::git::CommitFileChange;
use crate::state::{ActiveModal, ContextMenuTarget, PathFinderApp, SplitFocusArea};
use crate::theme_bridge::color_to_hsla;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{VirtualListScrollHandle, v_virtual_list};
use gpui_kit::{
    AnyElement, ClickEvent, Context, InteractiveElement, IntoElement, MouseButton, MouseDownEvent, ParentElement,
    SharedString, StatefulInteractiveElement, Styled, div, point, px, size,
};
use std::rc::Rc;

const INSPECTOR_FILE_ROW_HEIGHT: f32 = 22.0;

#[allow(clippy::too_many_arguments)]
pub(super) fn render_files_list(
    hash: &str,
    files: Rc<Vec<CommitFileChange>>,
    is_loading: bool,
    selected_file_idx: usize,
    is_focused: bool,
    scroll_handle: VirtualListScrollHandle,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);

    let body: AnyElement = if files.is_empty() {
        div()
            .size_full()
            .p(px(8.0))
            .text_xs()
            .text_color(muted)
            .child(if is_loading { cat.t("common.loading").to_string() } else { String::new() })
            .into_any_element()
    } else {
        let hash_owned = hash.to_string();
        let row_sizes = Rc::new(vec![size(px(0.0), px(INSPECTOR_FILE_ROW_HEIGHT)); files.len()]);
        v_virtual_list(cx.entity(), "ci-files-vlist", row_sizes, move |this, range, _window, cx| {
            let p = this.palette.clone();
            let fg = color_to_hsla(p.editor_fg);
            let accent = color_to_hsla(p.accent_blue);
            let sel_bg = color_to_hsla(p.list_active_selection_bg);
            let sel_fg = color_to_hsla(p.list_active_selection_fg);
            let hover = color_to_hsla(p.list_hover_bg);
            let active_idx = match &this.modal {
                ActiveModal::CommitInspector { selected_file_idx: idx, .. } => *idx,
                _ => selected_file_idx,
            };
            let show_full = this.ci_show_file_paths;
            let end = range.end.min(files.len());
            let mut out = Vec::with_capacity(end.saturating_sub(range.start));
            for (i, f) in files.iter().enumerate().take(end).skip(range.start) {
                let on = i == active_idx;
                let h_sel = hash_owned.clone();
                let h_ctx = hash_owned.clone();
                let fp_dbl = f.path.clone();
                let fp_ctx = f.path.clone();
                let fp_tip = f.path.clone();
                let label = if show_full {
                    f.path.clone()
                } else {
                    f.path.rsplit('/').next().unwrap_or(&f.path).to_string()
                };
                out.push(
                    div()
                        .id(SharedString::from(format!("ci-f-{i}")))
                        .debug_selector(move || format!("ci-f-{i}"))
                        .h(px(INSPECTOR_FILE_ROW_HEIGHT))
                        .w_full()
                        .pl(px(6.0))
                        .pr(px(14.0))
                        .rounded(px(3.0))
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .gap(px(5.0))
                        .text_xs()
                        .bg(if on { sel_bg } else { gpui_kit::transparent_black() })
                        .text_color(if on { sel_fg } else { fg })
                        .hover(move |s| if on { s.bg(sel_bg) } else { s.bg(hover) })
                        .tooltip(move |window, cx| Tooltip::new(fp_tip.clone()).build(window, cx))
                        .on_click(cx.listener(move |this, evt: &ClickEvent, window, cx| {
                            if evt.click_count() >= 2 {
                                this.open_commit_file_compare(h_sel.clone(), fp_dbl.clone(), i, cx);
                                return;
                            }
                            this.commit_inspector_focus = SplitFocusArea::List;
                            window.focus(&this.modal_focus_handle, cx);
                            this.modal =
                                ActiveModal::CommitInspector { hash: h_sel.clone(), selected_file_idx: i };
                            if let Some(tab) = this.active_tab() {
                                tab.commit_diff_scroll_handle.base_handle().set_offset(point(px(0.0), px(0.0)));
                            }
                            this.select_commit_file_async(i, cx);
                        }))
                        .on_mouse_down(
                            MouseButton::Right,
                            cx.listener(move |this, evt: &MouseDownEvent, window, cx| {
                                cx.stop_propagation();
                                this.commit_inspector_focus = SplitFocusArea::List;
                                window.focus(&this.modal_focus_handle, cx);
                                this.modal =
                                    ActiveModal::CommitInspector { hash: h_ctx.clone(), selected_file_idx: i };
                                this.select_commit_file_async(i, cx);
                                this.open_context_menu(
                                    ContextMenuTarget::CommitFile {
                                        commit_hash: h_ctx.clone(),
                                        path: fp_ctx.clone(),
                                        file_idx: i,
                                    },
                                    evt.position,
                                    cx,
                                );
                            }),
                        )
                        .child(
                            div()
                                .w(px(14.0))
                                .flex_shrink_0()
                                .font_weight(gpui_kit::FontWeight::BOLD)
                                .text_color(if on { sel_fg } else { accent })
                                .child(f.status.short_badge()),
                        )
                        .child(div().flex_1().min_w(px(0.0)).overflow_hidden().whitespace_nowrap().child(label)),
                );
            }
            out
        })
        .track_scroll(&scroll_handle)
        .into_any_element()
    };

    div()
        .id("ci-files")
        .debug_selector(|| "ci-files".to_string())
        .relative()
        .size_full()
        .min_h(px(0.0))
        .overflow_hidden()
        .rounded(px(3.0))
        .border_1()
        .border_color(if is_focused { color_to_hsla(p.focus_border) } else { border })
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, window, cx| {
                this.commit_inspector_focus = SplitFocusArea::List;
                window.focus(&this.modal_focus_handle, cx);
                cx.notify();
            }),
        )
        .child(body)
        .vertical_scrollbar(&scroll_handle)
}
