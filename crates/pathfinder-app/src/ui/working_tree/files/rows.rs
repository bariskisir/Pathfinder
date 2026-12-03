use super::handle_file_row_click;
use crate::state::{ContextMenuTarget, FILE_ROW_HEIGHT, FocusedPane, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::working_tree::change_color;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{VirtualListScrollHandle, v_virtual_list};
use gpui_kit::{
    AnyElement, Context, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    ParentElement, Pixels, SharedString, Size, StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::{Catalog, PathFinderPalette};
use pathfinder_git::FileStatusEntry;
use std::rc::Rc;

pub(super) fn render_files_body(
    files_rc: Rc<Vec<FileStatusEntry>>,
    row_sizes: Rc<Vec<Size<Pixels>>>,
    files_scroll_handle: VirtualListScrollHandle,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> AnyElement {
    let bg = color_to_hsla(p.editor_bg);
    let muted = color_to_hsla(p.muted_fg);

    if files_rc.is_empty() {
        return div()
            .flex_1()
            .w_full()
            .p(px(14.0))
            .text_xs()
            .text_color(muted)
            .child(cat.t("files.empty").to_string())
            .into_any_element();
    }

    let vlist = v_virtual_list(
        cx.entity().clone(),
        "files-vlist",
        row_sizes,
        move |this, range, _window, cx| {
            let p = this.palette.clone();
            let bg = color_to_hsla(p.editor_bg);
            let fg = color_to_hsla(p.editor_fg);
            let muted = color_to_hsla(p.muted_fg);
            let sel_bg = color_to_hsla(p.list_active_selection_bg);
            let sel_fg = color_to_hsla(p.list_active_selection_fg);
            let hover = color_to_hsla(p.list_hover_bg);

            let show_rename_src = this.settings.file_filters.show_rename_sources;
            let selected_files = this
                .active_tab()
                .map(|t| t.selected_files.as_slice())
                .unwrap_or(&[]);

            let end = range.end.min(files_rc.len());
            let mut out = Vec::with_capacity(end.saturating_sub(range.start));

            for (idx, f) in files_rc.iter().enumerate().take(end).skip(range.start) {
                let is_sel = selected_files.iter().any(|s| s == &f.path);
                let kind = f.primary_change_kind();
                let color = change_color(kind, &p);
                let idx_color = if is_sel {
                    sel_fg
                } else {
                    change_color(f.index, &p)
                };
                let wt_color = if is_sel {
                    sel_fg
                } else {
                    change_color(f.worktree, &p)
                };
                let p_sel = f.path.clone();
                let p_ctx = f.path.clone();
                let (is_unstaged, is_untracked, is_conflict, is_staged) = (
                    f.is_unstaged(),
                    f.is_untracked(),
                    f.is_conflict,
                    f.is_staged(),
                );
                let name_lbl = match (show_rename_src, &f.orig_path) {
                    (true, Some(orig)) => format!("{} ← {orig}", f.file_name()),
                    _ => f.file_name().to_string(),
                };
                let wt_lbl = if is_unstaged
                    || is_untracked
                    || is_conflict
                    || f.is_assume_unchanged()
                    || f.is_skip_worktree()
                {
                    f.worktree.label()
                } else {
                    "-"
                };

                out.push(
                    div()
                        .id(SharedString::from(format!("file-row-{idx}")))
                        .debug_selector(move || format!("file-row-{idx}"))
                        .h(px(FILE_ROW_HEIGHT))
                        .w_full()
                        .pl(px(8.0))
                        .pr(px(14.0))
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .cursor_pointer()
                        .text_xs()
                        .bg(if is_sel { sel_bg } else { bg })
                        .text_color(if is_sel { sel_fg } else { fg })
                        .hover(move |s| if is_sel { s.bg(sel_bg) } else { s.bg(hover) })
                        .on_click(cx.listener(move |this, evt: &gpui_kit::ClickEvent, w, cx| {
                            handle_file_row_click(
                                this,
                                evt,
                                &p_sel,
                                is_conflict,
                                is_staged,
                                is_unstaged,
                                w,
                                cx,
                            );
                        }))
                        .on_mouse_down(
                            MouseButton::Right,
                            cx.listener(move |this, evt: &MouseDownEvent, w, cx| {
                                cx.stop_propagation();
                                this.focus_pane(FocusedPane::Files, w, cx);
                                let already = this
                                    .active_tab()
                                    .is_some_and(|t| t.selected_files.iter().any(|x| x == &p_ctx));
                                if !already {
                                    this.select_file(p_ctx.clone(), false, cx);
                                }
                                this.open_context_menu(
                                    ContextMenuTarget::File {
                                        path: p_ctx.clone(),
                                        is_staged,
                                        is_unstaged,
                                        is_untracked,
                                        is_conflict,
                                    },
                                    evt.position,
                                    cx,
                                );
                            }),
                        )
                        .child(
                            div()
                                .w(px(26.0))
                                .font_weight(gpui_kit::FontWeight::BOLD)
                                .text_color(if is_sel { sel_fg } else { color })
                                .child(f.primary_change_kind().short_badge()),
                        )
                        .child(
                            div()
                                .w(px(180.0))
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_color(if is_sel { sel_fg } else { color })
                                .child(name_lbl),
                        )
                        .child(
                            div()
                                .flex_1()
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_color(if is_sel { sel_fg } else { muted })
                                .child(f.relative_dir().to_string()),
                        )
                        .child(div().w(px(74.0)).text_color(idx_color).child(if is_staged {
                            f.index.label()
                        } else {
                            "-"
                        }))
                        .child(div().w(px(86.0)).text_color(wt_color).child(wt_lbl)),
                );
            }
            out
        },
    )
    .track_scroll(&files_scroll_handle);

    div()
        .id("files-scroll-container")
        .relative()
        .flex_1()
        .w_full()
        .overflow_hidden()
        .bg(bg)
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, w, cx| {
                this.focus_pane(FocusedPane::Files, w, cx);
            }),
        )
        .child(vlist)
        .vertical_scrollbar(&files_scroll_handle)
        .into_any_element()
}
