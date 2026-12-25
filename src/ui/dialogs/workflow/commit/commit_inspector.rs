use super::inspector_controls::render_inspector_diff_controls;
use super::inspector_file_bar::render_file_action_bar;
use super::inspector_files::render_files_list;
use super::inspector_footer::render_footer;
use super::inspector_header::render_commit_meta_card;
use crate::foundation::PathFinderPalette;
use crate::git::DiffScope;
use crate::state::layout_persist::{on_split_resize, update_clamped};
use crate::state::{PathFinderApp, SplitFocusArea};
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::file_compare::file_compare_change_count;
use crate::ui::views::overview_ruler::render_overview_ruler;
use crate::ui::working_tree::render_diff_body_with_nav;
use gpui_kit::component::resizable::{h_resizable, resizable_panel};
use gpui_kit::{
    Context, InteractiveElement, IntoElement, MouseButton, ParentElement, Styled, div,
    prelude::FluentBuilder as _, px,
};
use std::collections::HashSet;

pub(super) fn render(
    app: &mut PathFinderApp,
    hash: String,
    selected_file_idx: usize,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let border = color_to_hsla(p.border);

    let Some((commit_opt, sig, note, files, is_loading, diffs, ruler, diff_scroll, pending_scroll)) =
        app.active_tab().map(|t| {
            let cm = t
                .log_graph
                .iter()
                .chain(t.journal.iter())
                .find(|r| r.commit.hash == hash)
                .map(|r| r.commit.clone());
            (
                cm,
                t.selected_commit_sig.clone(),
                t.selected_commit_note.clone(),
                t.selected_commit_files.clone(),
                t.loading_commit_hash.as_deref() == Some(hash.as_str()),
                t.selected_commit_diffs.clone(),
                t.selected_commit_overview_ruler.clone(),
                t.commit_diff_scroll_handle.clone(),
                t.pending_commit_diff_scroll.clone(),
            )
        })
    else {
        return (t("dialog.commit_inspector_title"), 0.0, div().into_any_element());
    };

    let subject = commit_opt.as_ref().map(|c| c.subject.clone()).unwrap_or_else(|| hash.clone());
    let ci_focus = app.commit_inspector_focus;
    let show_paths = app.ci_show_file_paths;
    let flist = render_files_list(
        &hash,
        &files,
        is_loading,
        show_paths,
        selected_file_idx,
        ci_focus == SplitFocusArea::List,
        app.commit_inspector_files_scroll.clone(),
        p,
        &cat,
        cx,
    );

    let empty_sel = HashSet::new();
    let active_file_path = files.get(selected_file_idx).map(|f| f.path.clone());
    let file_action_bar =
        active_file_path.map(|fp| render_file_action_bar(&hash, fp, selected_file_idx, p, &cat, cx));
    let total_changes = file_compare_change_count(diffs.first());
    let active_change_idx = app.commit_inspector_change_idx.min(total_changes.saturating_sub(1));
    let diff_controls = render_inspector_diff_controls(
        total_changes,
        active_change_idx,
        app.settings.diff_mode,
        app.settings.diff_compact,
        app.settings.diff_context_lines,
        app.settings.diff_word_wrap,
        app.settings.ignore_whitespace,
        p,
        &cat,
        cx,
    );
    let diff_box = div()
        .id("ci-diff-box")
        .debug_selector(|| "ci-diff-box".to_string())
        .flex_1()
        .min_w(px(0.0))
        .h_full()
        .rounded(px(3.0))
        .border_1()
        .border_color(if ci_focus == SplitFocusArea::Code { color_to_hsla(p.focus_border) } else { border })
        .flex()
        .flex_col()
        .overflow_hidden()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, window, cx| {
                this.commit_inspector_focus = SplitFocusArea::Code;
                window.focus(&this.modal_focus_handle, cx);
                cx.notify();
            }),
        )
        .when_some(file_action_bar, gpui_kit::ParentElement::child)
        .child(diff_controls)
        .child(
            div()
                .flex_1()
                .min_h(px(0.0))
                .w_full()
                .flex()
                .overflow_hidden()
                .child(
                    div()
                        .relative()
                        .flex_1()
                        .min_w(px(0.0))
                        .h_full()
                        .flex()
                        .flex_col()
                        .overflow_hidden()
                        .child(render_diff_body_with_nav(
                            diffs.first(),
                            &DiffScope::Commit(hash.clone()),
                            app.settings.diff_mode,
                            app.settings.diff_word_wrap,
                            &empty_sel,
                            p,
                            &cat,
                            diff_scroll,
                            pending_scroll,
                            (total_changes > 0).then_some(active_change_idx),
                            cx,
                        ))
                        .when(is_loading, |el| {
                            el.child(crate::ui::views::render_loading_overlay(
                                "ci-diff-loading",
                                t("common.loading"),
                                p,
                            ))
                        }),
                )
                .child(render_overview_ruler(
                    "ci-overview-ruler",
                    "ci-ruler-marker",
                    &ruler,
                    (total_changes > 0).then_some(active_change_idx),
                    p,
                    crate::state::PathFinderApp::jump_to_commit_diff_change,
                    cx,
                )),
        );

    let hide_file_list = app.ci_hide_file_list;
    let footer = render_footer(&hash, &subject, hide_file_list, show_paths, p, &cat, cx);
    let title =
        format!("{} — {}", t("dialog.commit_inspector_title"), crate::foundation::truncate_chars(&hash, 10));
    let meta_open = app.ci_meta_expanded;
    let meta = render_commit_meta_card(hash, commit_opt.as_ref(), sig, note, p, &cat);
    let files_w = app.settings.layout_ratios.inspector_files_px.clamp(110.0, 560.0);
    let epoch = app.layout_reset_epoch;
    let body_content: gpui_kit::AnyElement = if hide_file_list {
        diff_box.into_any_element()
    } else {
        h_resizable(gpui_kit::SharedString::from(format!("ci-split-{epoch}")))
            .on_resize(on_split_resize(cx.entity(), |sizes, lr| {
                sizes
                    .first()
                    .is_some_and(|w| update_clamped(&mut lr.inspector_files_px, f32::from(*w), 110.0, 560.0))
            }))
            .child(resizable_panel().size(px(files_w)).size_range(px(110.0)..px(560.0)).child(flist))
            .child(resizable_panel().child(diff_box))
            .into_any_element()
    };

    (
        title,
        0.0,
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .overflow_hidden()
            .when(meta_open, |el| el.child(meta))
            .child(div().flex_1().min_h(px(0.0)).w_full().overflow_hidden().child(body_content))
            .child(footer)
            .into_any_element(),
    )
}
