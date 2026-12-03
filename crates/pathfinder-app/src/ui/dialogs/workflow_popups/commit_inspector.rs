use super::inspector_file_bar::render_file_action_bar;
use super::inspector_files::render_files_list;
use super::inspector_footer::render_footer;
use super::inspector_header::render_commit_meta_card;
use crate::state::{PathFinderApp, SplitFocusArea};
use crate::theme_bridge::color_to_hsla;
use crate::ui::working_tree::render_diff_body;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, MouseButton, ParentElement,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder as _, px,
};
use pathfinder_core::PathFinderPalette;
use pathfinder_git::DiffScope;
use std::collections::HashSet;
use std::rc::Rc;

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

    let (commit_opt, sig, note, files, diffs) = app
        .active_tab()
        .map(|t| {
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
                t.selected_commit_diffs.clone(),
            )
        })
        .unwrap_or_else(|| (None, None, None, Rc::new(Vec::new()), Rc::new(Vec::new())));

    let subject = commit_opt
        .as_ref()
        .map(|c| c.subject.clone())
        .unwrap_or_else(|| hash.clone());
    let ci_focus = app.commit_inspector_focus;
    let files_scroll = app.commit_inspector_files_scroll.clone();
    let flist = render_files_list(
        &hash,
        &files,
        selected_file_idx,
        ci_focus == SplitFocusArea::List,
        files_scroll,
        p,
        &cat,
        cx,
    );

    let empty_sel = HashSet::new();
    let active_file_path = files.get(selected_file_idx).map(|f| f.path.clone());
    let file_action_bar = active_file_path.map(|fp| render_file_action_bar(&hash, fp, p, &cat, cx));
    let diff_scroll = app
        .active_tab()
        .map(|t| t.commit_diff_scroll_handle.clone())
        .unwrap_or_else(gpui_kit::component::VirtualListScrollHandle::new);
    let diff_focused = ci_focus == SplitFocusArea::Code;

    let diff_box = div()
        .id("ci-diff-box")
        .debug_selector(|| "ci-diff-box".to_string())
        .flex_1()
        .min_w(px(0.0))
        .h_full()
        .rounded(px(3.0))
        .border_1()
        .border_color(if diff_focused {
            color_to_hsla(p.focus_border)
        } else {
            border
        })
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
        .when_some(file_action_bar, |el, bar| el.child(bar))
        .child(render_diff_body(
            diffs.first(),
            &DiffScope::WorkingTreeVsHead,
            app.settings.diff_mode,
            &empty_sel,
            p,
            &cat,
            false,
            diff_scroll,
            cx,
        ));

    let footer = render_footer(&hash, &subject, p, &cat, cx);
    let title = format!(
        "{} — {}",
        t("dialog.commit_inspector_title"),
        &hash[..hash.len().min(10)]
    );
    let meta_card = render_commit_meta_card(hash, commit_opt.as_ref(), sig, note, p, &cat);
    let meta_open = app.ci_meta_expanded;
    let toggle_tab = div()
        .id("ci-meta-toggle")
        .debug_selector(|| "ci-meta-toggle".to_string())
        .flex_shrink_0()
        .h(px(20.0))
        .px(px(8.0))
        .rounded(px(4.0))
        .border_1()
        .border_color(border)
        .bg(color_to_hsla(p.widget_bg))
        .flex()
        .items_center()
        .gap(px(6.0))
        .text_xs()
        .text_color(color_to_hsla(p.muted_fg))
        .cursor_pointer()
        .hover(|s| s.text_color(color_to_hsla(p.editor_fg)))
        .on_click(cx.listener(|this, _, _, cx| {
            this.ci_meta_expanded = !this.ci_meta_expanded;
            cx.notify();
        }))
        .child(if meta_open { "▾" } else { "▸" })
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .overflow_hidden()
                .whitespace_nowrap()
                .child(subject.clone()),
        );

    (
        title,
        0.0,
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .overflow_hidden()
            .child(toggle_tab)
            .when(meta_open, |el| el.child(meta_card))
            .child(
                div()
                    .flex_1()
                    .min_h(px(0.0))
                    .w_full()
                    .flex()
                    .gap(px(8.0))
                    .overflow_hidden()
                    .child(flist)
                    .child(diff_box),
            )
            .child(footer)
            .into_any_element(),
    )
}
