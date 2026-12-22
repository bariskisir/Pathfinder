use crate::state::{ActiveModal, ActiveSpecialView, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use gpui_kit::{
    AnyElement, Context, Entity, FontWeight, InteractiveElement, IntoElement, KeyDownEvent,
    ParentElement, StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder as _,
    px,
};
use pathfinder_core::{APP_NAME, PathFinderPalette};

pub(crate) fn inspector_window_title(app: &PathFinderApp) -> String {
    match &app.modal {
        ActiveModal::CommitInspector { hash, .. } => format!(
            "{} — {} - {APP_NAME}",
            app.t("dialog.commit_inspector_title"),
            pathfinder_core::truncate_chars(hash, 10)
        ),
        ActiveModal::StashInspector {
            selector, message, ..
        } => {
            if message.is_empty() {
                format!("{selector} - {APP_NAME}")
            } else {
                format!("{selector} — {message} - {APP_NAME}")
            }
        }
        _ => APP_NAME.to_string(),
    }
}

pub(crate) fn special_view_window_title(app: &PathFinderApp) -> String {
    let Some(tab) = app.active_tab() else {
        return APP_NAME.to_string();
    };
    let prefix = match &tab.special_view {
        ActiveSpecialView::FileCompare { path, .. } => {
            format!("[{path}] - {}", app.t("view.file_compare_title"))
        }
        ActiveSpecialView::Blame { path, revision, .. } => {
            let fname = path.rsplit('/').next().unwrap_or(path);
            let rev_suffix = revision
                .as_deref()
                .map(|r| format!("@{}", pathfinder_core::truncate_chars(r, 8)))
                .unwrap_or_default();
            format!("{fname} - {} {path}{rev_suffix}", app.t("view.blame_title"))
        }
        ActiveSpecialView::ConflictSolver(doc) => {
            format!("{} — {}", app.t("view.conflict_solver_title"), doc.path)
        }
        ActiveSpecialView::IndexEditor { path, .. } => {
            let fname = path.rsplit('/').next().unwrap_or(path);
            format!("{fname} - {}", app.t("view.index_editor_title"))
        }
        ActiveSpecialView::FileHistory { path, .. } => {
            format!("{} — {path}", app.t("view.file_history_title"))
        }
        ActiveSpecialView::GrepSearch { .. } => app.t("view.grep_title").to_string(),
        ActiveSpecialView::InteractiveRebase { .. } => {
            app.t("view.interactive_rebase_title").to_string()
        }
        ActiveSpecialView::Reflog { .. } => app.t("view.reflog_title").to_string(),
        ActiveSpecialView::CompareDiff {
            base_ref,
            target_ref,
            ..
        } => format!(
            "{} — {base_ref} ↔ {target_ref}",
            app.t("view.compare_title")
        ),
        ActiveSpecialView::Investigate { .. } => app.t("view.investigate_title").to_string(),
        ActiveSpecialView::ReviewBoard { .. } => app.t("view.review_board_title").to_string(),
        ActiveSpecialView::None => return APP_NAME.to_string(),
    };
    format!("{prefix} - {APP_NAME}")
}

/// Renders the full-window chrome for a detached Commit Details or Stash Details OS window.
pub(crate) fn render_detached_inspector_chrome(
    app: &PathFinderApp,
    title: String,
    body: AnyElement,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> AnyElement {
    let border = color_to_hsla(p.border);
    let panel_bg = color_to_hsla(p.panel_bg);
    let card_bg = color_to_hsla(p.widget_bg);
    let hover_bg = color_to_hsla(p.list_hover_bg);
    let is_ci = matches!(app.modal, ActiveModal::CommitInspector { .. });
    let meta_open = app.ci_meta_expanded;

    div()
        .id("commit-inspector-popup")
        .debug_selector(|| "commit-inspector-popup".to_string())
        .size_full()
        .flex()
        .flex_col()
        .overflow_hidden()
        .child(
            div()
                .flex_shrink_0()
                .px(px(14.0))
                .py(px(8.0))
                .bg(panel_bg)
                .border_b_1()
                .border_color(border)
                .flex()
                .items_center()
                .gap(px(6.0))
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(color_to_hsla(p.tab_active_fg))
                        .child(title),
                )
                .when(is_ci, |el| {
                    el.child(
                        div()
                            .id("ci-meta-toggle")
                            .debug_selector(|| "ci-meta-toggle".to_string())
                            .px(px(6.0))
                            .py(px(1.0))
                            .rounded(px(3.0))
                            .bg(card_bg)
                            .border_1()
                            .border_color(border)
                            .cursor_pointer()
                            .text_xs()
                            .text_color(color_to_hsla(p.tab_active_fg))
                            .hover(move |s| s.bg(hover_bg))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.ci_meta_expanded = !this.ci_meta_expanded;
                                cx.notify();
                            }))
                            .child(if meta_open { "▴" } else { "▾" }),
                    )
                }),
        )
        .child(
            div()
                .flex_1()
                .min_h(px(0.0))
                .w_full()
                .p(px(10.0))
                .overflow_hidden()
                .flex()
                .flex_col()
                .child(body),
        )
        .into_any_element()
}

pub(crate) fn handle_detached_inspector_keydown(
    app: &Entity<PathFinderApp>,
    evt: &KeyDownEvent,
    window: &mut Window,
    cx: &mut gpui_kit::App,
) -> bool {
    if evt.keystroke.key == "escape" {
        let closed_menu = app.update(cx, |this, cx| {
            if this.context_menu.take().is_some() {
                cx.notify();
                return true;
            }
            this.record_detail_window_bounds(
                super::state::DetailWindowSlot::Inspector,
                window,
                true,
            );
            this.detail_windows.inspector.handle = None;
            this.detail_windows.inspector.last_key = None;
            if this.has_detached_inspector_modal() {
                this.close_inspector_modal(cx);
            } else {
                cx.notify();
            }
            false
        });
        if !closed_menu {
            window.remove_window();
        }
        return true;
    }
    app.update(cx, |this, cx| {
        this.handle_commit_inspector_key(&evt.keystroke.key, cx)
    })
}
