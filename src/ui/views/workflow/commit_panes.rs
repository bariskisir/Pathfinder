use crate::foundation::{Catalog, PathFinderPalette};
use crate::git::{CommitFileChange, DiffScope, FileDiff};
use crate::state::{ContextMenuTarget, FocusedPane, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::render_loading_overlay;
use crate::ui::working_tree::{
    change_color, pane_header_with_slot, render_changes_pane, render_diff_body, render_files_pane,
};
use gpui_kit::component::VirtualListScrollHandle;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, ClickEvent, Context, InteractiveElement, IntoElement, MouseButton, MouseDownEvent, ParentElement,
    SharedString, StatefulInteractiveElement, Styled, Window, div, px,
};
use std::collections::HashSet;

#[allow(clippy::too_many_arguments)]
pub(super) fn render_center_bottom(
    app: &mut PathFinderApp,
    show_wt: bool,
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
                    &DiffScope::WorkingTreeVsHead,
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
    commit_files: &[CommitFileChange],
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
    let (fg, sel_bg, sel_fg, hover) = (
        color_to_hsla(p.editor_fg),
        color_to_hsla(p.list_active_selection_bg),
        color_to_hsla(p.list_active_selection_fg),
        color_to_hsla(p.list_hover_bg),
    );
    let wf_scroll = app.wf_commit_files_scroll.clone();
    let mut flist = div()
        .id("wf-cfiles-scroll")
        .debug_selector(|| "wf-cfiles-scroll".to_string())
        .size_full()
        .overflow_y_scroll()
        .track_scroll(&wf_scroll)
        .p(px(6.0))
        .pr(px(12.0))
        .flex()
        .flex_col()
        .gap(px(2.0))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, w, cx| this.focus_pane(FocusedPane::CommitFiles, w, cx)),
        );
    const MAX_FILES: usize = 500;
    for (i, cf) in commit_files.iter().take(MAX_FILES).enumerate() {
        let is_sel = i == selected_file_idx;
        let status_col = change_color(cf.status, p);
        let row_bg = if is_sel { sel_bg } else { gpui_kit::transparent_black() };
        let hash_dbl = selected_hash.clone();
        let path_dbl = cf.path.clone();
        let hash_ctx = selected_hash.clone();
        let path_ctx = cf.path.clone();
        let path_tip = cf.path.clone();
        flist = flist.child(
            div()
                .id(SharedString::from(format!("wf-cf-{i}")))
                .debug_selector(move || format!("wf-cf-{i}"))
                .flex_shrink_0()
                .px(px(6.0))
                .py(px(3.0))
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
                                ContextMenuTarget::CommitFile { commit_hash, path: path_ctx.clone(), file_idx: i },
                                evt.position,
                                cx,
                            );
                        }
                    }),
                )
                .child(
                    div()
                        .w(px(16.0))
                        .font_weight(gpui_kit::FontWeight::BOLD)
                        .text_color(if is_sel { sel_fg } else { status_col })
                        .child(cf.status.short_badge()),
                )
                .child(cf.path.clone()),
        );
    }
    if commit_files.len() > MAX_FILES {
        let (shown_s, total_s) = (MAX_FILES.to_string(), commit_files.len().to_string());
        flist = flist.child(
            div()
                .px(px(6.0))
                .py(px(4.0))
                .text_xs()
                .text_color(color_to_hsla(p.muted_fg))
                .child(cat.tf("log.files_truncated", &[("shown", &shown_s), ("total", &total_s)])),
        );
    }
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
        .child(pane_header_with_slot(
            format!("{} ({})", cat.t("workflow.commit_files"), commit_files.len()),
            p,
            open_btn,
        ))
        .child(
            div()
                .id("wf-cfiles-wrap")
                .relative()
                .flex_1()
                .min_h(px(0.0))
                .w_full()
                .overflow_hidden()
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
