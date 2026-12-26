use crate::foundation::{Catalog, PathFinderPalette};
use crate::git::{CommitFileChange, DiffScope, FileDiff};
use crate::state::{ContextMenuTarget, FocusedPane, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::render_loading_overlay;
use crate::ui::working_tree::{
    change_color, pane_header_with_slot, render_changes_pane, render_diff_body, render_files_pane,
};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{VirtualListScrollHandle, v_virtual_list};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, ClickEvent, Context, InteractiveElement, IntoElement, MouseButton, MouseDownEvent, ParentElement,
    SharedString, StatefulInteractiveElement, Styled, Window, div, px, size,
};
use std::collections::HashSet;
use std::rc::Rc;

const WORKFLOW_COMMIT_FILE_ROW_HEIGHT: f32 = 22.0;

#[allow(clippy::too_many_arguments)]
pub(super) fn render_center_bottom(
    app: &mut PathFinderApp,
    show_wt: bool,
    selected_hash: Option<&str>,
    commit_diffs: &[FileDiff],
    commit_diff_scroll: VirtualListScrollHandle,
    diff_loading: bool,
    p: &PathFinderPalette,
    cat: &Catalog,
    window: &mut Window,
    cx: &mut Context<PathFinderApp>,
) -> AnyElement {
    if show_wt {
        return render_changes_pane(app, window, cx).into_any_element();
    }
    let bg = color_to_hsla(p.editor_bg);
    let empty_sel = HashSet::new();
    let active_diff = commit_diffs.first();
    let scope = selected_hash.map(|h| DiffScope::Commit(h.to_string())).unwrap_or(DiffScope::WorkingTreeVsHead);
    let diff_title = active_diff
        .map(|d| {
            format!("{} — {} (+{} -{})", cat.t("workflow.commit_diff"), d.display_path(), d.additions, d.deletions)
        })
        .unwrap_or_else(|| cat.t("workflow.commit_diff").to_string());
    div()
        .id("wf-commit-diff")
        .debug_selector(|| "wf-commit-diff".to_string())
        .size_full()
        .flex()
        .flex_col()
        .bg(bg)
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, w, cx| {
                this.focus_pane(FocusedPane::CommitDiff, w, cx);
                cx.notify();
            }),
        )
        .child(pane_header_with_slot(diff_title, p, None))
        .child(
            div()
                .relative()
                .flex()
                .flex_col()
                .flex_1()
                .min_h(px(0.0))
                .w_full()
                .overflow_hidden()
                .child(render_diff_body(
                    active_diff,
                    &scope,
                    app.settings.diff_mode,
                    &empty_sel,
                    p,
                    cat,
                    false,
                    commit_diff_scroll,
                    cx,
                ))
                .when(diff_loading, |el| {
                    el.child(render_loading_overlay("wf-diff-loading", cat.t("common.loading").to_string(), p))
                }),
        )
        .into_any_element()
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_right_top(
    app: &mut PathFinderApp,
    show_wt: bool,
    selected_hash: Option<String>,
    commit_files: Rc<Vec<CommitFileChange>>,
    selected_file_idx: usize,
    loading_files: bool,
    p: &PathFinderPalette,
    cat: &Catalog,
    window: &mut Window,
    cx: &mut Context<PathFinderApp>,
) -> AnyElement {
    if show_wt {
        return render_files_pane(app, window, cx).into_any_element();
    }
    let wf_scroll = app.wf_commit_files_scroll.clone();
    let files_count = commit_files.len();
    let flist: AnyElement = if commit_files.is_empty() {
        div().size_full().into_any_element()
    } else {
        let hash_for_rows = selected_hash.clone();
        let row_sizes = Rc::new(vec![size(px(0.0), px(WORKFLOW_COMMIT_FILE_ROW_HEIGHT)); files_count]);
        v_virtual_list(cx.entity(), "wf-cfiles-vlist", row_sizes, move |this, range, _window, cx| {
            let p = this.palette.clone();
            let fg = color_to_hsla(p.editor_fg);
            let sel_bg = color_to_hsla(p.list_active_selection_bg);
            let sel_fg = color_to_hsla(p.list_active_selection_fg);
            let hover = color_to_hsla(p.list_hover_bg);
            let cur_idx = this.active_tab().map_or(selected_file_idx, |t| t.selected_commit_file_idx);
            let end = range.end.min(commit_files.len());
            let mut out = Vec::with_capacity(end.saturating_sub(range.start));
            for (i, cf) in commit_files.iter().enumerate().take(end).skip(range.start) {
                let is_sel = i == cur_idx;
                let status_col = change_color(cf.status, &p);
                let row_bg = if is_sel { sel_bg } else { gpui_kit::transparent_black() };
                let hash_dbl = hash_for_rows.clone();
                let path_dbl = cf.path.clone();
                let hash_ctx = hash_for_rows.clone();
                let path_ctx = cf.path.clone();
                let path_tip = cf.path.clone();
                out.push(
                    div()
                        .id(SharedString::from(format!("wf-cf-{i}")))
                        .debug_selector(move || format!("wf-cf-{i}"))
                        .h(px(WORKFLOW_COMMIT_FILE_ROW_HEIGHT))
                        .w_full()
                        .pl(px(8.0))
                        .pr(px(14.0))
                        .rounded(px(3.0))
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .text_xs()
                        .bg(row_bg)
                        .text_color(if is_sel { sel_fg } else { fg })
                        .hover(move |s| if is_sel { s.bg(sel_bg) } else { s.bg(hover) })
                        .tooltip(move |w, cx| Tooltip::new(path_tip.clone()).build(w, cx))
                        .on_click(cx.listener(move |this, evt: &ClickEvent, w, cx| {
                            this.focus_pane(FocusedPane::CommitFiles, w, cx);
                            this.select_commit_file_async(i, cx);
                            if evt.click_count() >= 2
                                && let Some(h) = hash_dbl.clone()
                            {
                                this.open_commit_file_compare(h, path_dbl.clone(), i, cx);
                            }
                        }))
                        .on_mouse_down(
                            MouseButton::Right,
                            cx.listener(move |this, evt: &MouseDownEvent, w, cx| {
                                cx.stop_propagation();
                                this.focus_pane(FocusedPane::CommitFiles, w, cx);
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
                                .w(px(16.0))
                                .flex_shrink_0()
                                .font_weight(gpui_kit::FontWeight::BOLD)
                                .text_color(if is_sel { sel_fg } else { status_col })
                                .child(cf.status.short_badge()),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.0))
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .child(cf.path.clone()),
                        ),
                );
            }
            out
        })
        .track_scroll(&wf_scroll)
        .into_any_element()
    };
    let details_lbl = cat.t("workflow.details").to_string();
    let open_btn = selected_hash.map(|h| {
        div()
            .id("wf-open-insp")
            .cursor_pointer()
            .text_xs()
            .text_color(color_to_hsla(p.accent_blue))
            .on_click(cx.listener(move |this, _, _, cx| this.inspect_commit_popup(h.clone(), cx)))
            .child(details_lbl)
            .into_any_element()
    });
    div()
        .size_full()
        .flex()
        .flex_col()
        .bg(color_to_hsla(p.sidebar_bg))
        .border_b_1()
        .border_color(color_to_hsla(p.border))
        .child(pane_header_with_slot(format!("{} ({files_count})", cat.t("workflow.commit_files")), p, open_btn))
        .child(
            div()
                .id("wf-cfiles-scroll")
                .debug_selector(|| "wf-cfiles-scroll".to_string())
                .relative()
                .flex_1()
                .min_h(px(0.0))
                .w_full()
                .overflow_hidden()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, w, cx| this.focus_pane(FocusedPane::CommitFiles, w, cx)),
                )
                .child(flist)
                .vertical_scrollbar(&wf_scroll)
                .when(loading_files, |el| {
                    el.child(render_loading_overlay(
                        "wf-cfiles-loading",
                        cat.t("log.loading_details").to_string(),
                        p,
                    ))
                }),
        )
        .into_any_element()
}
