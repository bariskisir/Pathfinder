use crate::foundation::{Catalog, PathFinderPalette};
use crate::git::CommitFileChange;
use crate::state::{ColumnResizeTarget, ContextMenuTarget, FocusedPane, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::format::file_state_icon_name;
use crate::ui::widgets::col_resize_handle;
use crate::ui::working_tree::{PaneTabSpec, change_color, render_pane_tab_header};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{Icon, VirtualListScrollHandle, v_virtual_list};
use gpui_kit::{
    AnyElement, ClickEvent, Context, InteractiveElement, IntoElement, MouseButton, MouseDownEvent, ParentElement,
    SharedString, StatefulInteractiveElement, Styled, div, px, size,
};
use std::rc::Rc;

const LOG_COMMIT_FILE_ROW_HEIGHT: f32 = 20.0;

#[allow(clippy::too_many_arguments)]
pub(super) fn render_commit_files_panel(
    selected_hash: Option<&str>,
    commit_files: Rc<Vec<CommitFileChange>>,
    selected_file_idx: usize,
    file_actions: Option<AnyElement>,
    scroll_handle: VirtualListScrollHandle,
    focused: bool,
    name_w: f32,
    mod_w: f32,
    active_drag: Option<ColumnResizeTarget>,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let bg = color_to_hsla(p.editor_bg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);

    let tab_label = if commit_files.is_empty() {
        cat.t("pane.files").to_string()
    } else {
        format!("{} ({})", cat.t("pane.files"), commit_files.len())
    };

    let header = render_pane_tab_header(
        vec![PaneTabSpec {
            id: "lg-files-tab",
            label: tab_label,
            active: true,
            on_select: Some(Box::new(|a, cx| {
                a.focused_pane = FocusedPane::CommitFiles;
                cx.notify();
            })),
            on_close: None,
        }],
        focused,
        file_actions,
        p,
        cx,
    );

    let col_header = div()
        .h(px(21.0))
        .w_full()
        .pl(px(8.0))
        .pr(px(14.0))
        .flex()
        .items_center()
        .bg(color_to_hsla(p.sidebar_bg))
        .border_b_1()
        .border_color(border)
        .text_xs()
        .text_color(muted)
        .child(
            div()
                .w(px(name_w))
                .flex_shrink_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .child(cat.t("files.col_name").to_string()),
        )
        .child(col_resize_handle(
            "col-resize-cf-name",
            ColumnResizeTarget::CommitFilesName,
            active_drag == Some(ColumnResizeTarget::CommitFilesName),
            p,
            cx,
        ))
        .child(
            div()
                .w(px(mod_w))
                .flex_shrink_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .child(cat.t("files.col_modification").to_string()),
        )
        .child(col_resize_handle(
            "col-resize-cf-mod",
            ColumnResizeTarget::CommitFilesMod,
            active_drag == Some(ColumnResizeTarget::CommitFilesMod),
            p,
            cx,
        ))
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .overflow_hidden()
                .whitespace_nowrap()
                .child(cat.t("files.col_relative_dir").to_string()),
        );

    let files_body: AnyElement = if commit_files.is_empty() {
        div()
            .size_full()
            .bg(bg)
            .p(px(8.0))
            .text_xs()
            .text_color(muted)
            .child(if selected_hash.is_some() { cat.t("log.loading_details").to_string() } else { String::new() })
            .into_any_element()
    } else {
        let hash_owned = selected_hash.map(str::to_string);
        let row_sizes = Rc::new(vec![size(px(0.0), px(LOG_COMMIT_FILE_ROW_HEIGHT)); commit_files.len()]);
        v_virtual_list(cx.entity(), "lg-commit-files-vlist", row_sizes, move |this, range, _window, cx| {
            let p = this.palette.clone();
            let bg = color_to_hsla(p.editor_bg);
            let fg = color_to_hsla(p.editor_fg);
            let muted = color_to_hsla(p.muted_fg);
            let sel_bg = color_to_hsla(p.list_active_selection_bg);
            let sel_fg = color_to_hsla(p.list_active_selection_fg);
            let hover = color_to_hsla(p.list_hover_bg);
            let cur_idx = this.active_tab().map_or(selected_file_idx, |t| t.selected_commit_file_idx);
            let col_name_w = this.column_width(ColumnResizeTarget::CommitFilesName);
            let col_mod_w = this.column_width(ColumnResizeTarget::CommitFilesMod);
            let end = range.end.min(commit_files.len());
            let mut out = Vec::with_capacity(end.saturating_sub(range.start));
            for (i, f) in commit_files.iter().enumerate().take(end).skip(range.start) {
                let is_fsel = i == cur_idx;
                let color = change_color(f.status, &p);
                let (fname, rel_dir) = match f.path.rsplit_once('/') {
                    Some((dir, name)) => (name.to_string(), dir.to_string()),
                    None => (f.path.clone(), String::new()),
                };
                let path_dbl = f.path.clone();
                let hash_dbl = hash_owned.clone();
                let path_ctx = f.path.clone();
                let hash_ctx = hash_owned.clone();

                out.push(
                    div()
                        .id(SharedString::from(format!("lg-cf-{i}")))
                        .debug_selector(move || format!("lg-cf-{i}"))
                        .h(px(LOG_COMMIT_FILE_ROW_HEIGHT))
                        .w_full()
                        .pl(px(8.0))
                        .pr(px(14.0))
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .gap(px(7.0))
                        .text_xs()
                        .bg(if is_fsel { sel_bg } else { bg })
                        .text_color(if is_fsel { sel_fg } else { fg })
                        .hover(move |s| if is_fsel { s.bg(sel_bg) } else { s.bg(hover) })
                        .on_click(cx.listener(move |this, evt: &ClickEvent, window, cx| {
                            this.focus_pane(FocusedPane::CommitFiles, window, cx);
                            this.select_commit_file_async(i, cx);
                            if evt.click_count() >= 2
                                && let Some(h) = hash_dbl.clone()
                            {
                                this.open_commit_file_compare(h, path_dbl.clone(), i, cx);
                            }
                        }))
                        .on_mouse_down(
                            MouseButton::Right,
                            cx.listener(move |this, evt: &MouseDownEvent, window, cx| {
                                cx.stop_propagation();
                                this.focus_pane(FocusedPane::CommitFiles, window, cx);
                                this.select_commit_file_async(i, cx);
                                if let Some(commit_hash) = hash_ctx.clone() {
                                    this.open_context_menu(
                                        ContextMenuTarget::CommitFile {
                                            commit_hash,
                                            path: path_ctx.clone(),
                                            file_idx: i,
                                        },
                                        evt.position,
                                        cx,
                                    );
                                }
                            }),
                        )
                        .child(
                            div()
                                .w(px(col_name_w))
                                .flex_shrink_0()
                                .flex()
                                .items_center()
                                .gap(px(5.0))
                                .overflow_hidden()
                                .child(
                                    Icon::new(file_state_icon_name(f.status))
                                        .size(px(12.0))
                                        .text_color(if is_fsel { sel_fg } else { color }),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w(px(0.0))
                                        .overflow_hidden()
                                        .whitespace_nowrap()
                                        .child(fname),
                                ),
                        )
                        .child(
                            div()
                                .w(px(col_mod_w))
                                .flex_shrink_0()
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_color(if is_fsel { sel_fg } else { color })
                                .child(f.status.label()),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.0))
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_color(if is_fsel { sel_fg } else { muted })
                                .child(rel_dir),
                        ),
                );
            }
            out
        })
        .track_scroll(&scroll_handle)
        .into_any_element()
    };

    div().id("lg-commit-files-wrap").size_full().flex().flex_col().bg(bg).child(header).child(col_header).child(
        div()
            .id("lg-commit-files")
            .debug_selector(|| "lg-commit-files".to_string())
            .relative()
            .flex_1()
            .min_h(px(0.0))
            .w_full()
            .overflow_hidden()
            .bg(bg)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    this.focus_pane(FocusedPane::CommitFiles, window, cx);
                    cx.notify();
                }),
            )
            .child(files_body)
            .vertical_scrollbar(&scroll_handle),
    )
}
