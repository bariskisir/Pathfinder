use super::stash_inspector_files::render_stash_files_list;
use super::stash_inspector_footer::render_stash_footer;
use crate::state::layout_persist::{on_split_resize, update_clamped};
use crate::state::{PathFinderApp, SplitFocusArea};
use crate::theme_bridge::color_to_hsla;
use crate::ui::working_tree::render_diff_body;
use gpui_kit::component::resizable::{h_resizable, resizable_panel};
use gpui_kit::{
    Context, InteractiveElement, IntoElement, MouseButton, ParentElement, Styled, div, px,
};
use pathfinder_core::PathFinderPalette;
use pathfinder_git::DiffScope;
use std::collections::HashSet;
use std::rc::Rc;

/// Full-window multi-file Stash Inspector modal showing every changed file in a stash
/// with keyboard navigation, Split/Unified zero-gap diff, and Apply/Pop/Drop actions.
pub(super) fn render(
    app: &mut PathFinderApp,
    selector: String,
    message: String,
    selected_file_idx: usize,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);

    let (diffs, branch_hint, diff_scroll) = app
        .active_tab()
        .map(|tab| {
            let hint = tab
                .stashes
                .iter()
                .find(|s| s.selector == selector)
                .map(|s| s.branch_hint.clone())
                .unwrap_or_default();
            (
                tab.selected_stash_diffs.clone(),
                hint,
                tab.commit_diff_scroll_handle.clone(),
            )
        })
        .unwrap_or_else(|| {
            (
                Rc::new(Vec::new()),
                String::new(),
                gpui_kit::component::VirtualListScrollHandle::new(),
            )
        });

    let active_idx = if diffs.is_empty() {
        0
    } else {
        selected_file_idx.min(diffs.len() - 1)
    };
    let ci_focus = app.commit_inspector_focus;
    let show_paths = app.ci_show_file_paths;
    let hide_file_list = app.ci_hide_file_list;
    let files_box = render_stash_files_list(
        &selector,
        &message,
        &diffs,
        show_paths,
        active_idx,
        ci_focus == SplitFocusArea::List,
        app.commit_inspector_files_scroll.clone(),
        p,
        cx,
    );

    let empty_sel = HashSet::new();
    let diff_box = div()
        .id("si-diff-box")
        .debug_selector(|| "si-diff-box".to_string())
        .flex_1()
        .min_w(px(0.0))
        .h_full()
        .rounded(px(3.0))
        .border_1()
        .border_color(if ci_focus == SplitFocusArea::Code {
            color_to_hsla(p.focus_border)
        } else {
            border
        })
        .flex()
        .flex_col()
        .overflow_hidden()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, w, cx| {
                this.commit_inspector_focus = SplitFocusArea::Code;
                w.focus(&this.modal_focus_handle, cx);
                cx.notify();
            }),
        )
        .child(render_diff_body(
            diffs.get(active_idx),
            &DiffScope::WorkingTreeVsHead,
            app.settings.diff_mode,
            &empty_sel,
            p,
            &cat,
            false,
            diff_scroll,
            cx,
        ));

    let footer = render_stash_footer(
        selector.clone(),
        message.clone(),
        hide_file_list,
        show_paths,
        p,
        &cat,
        cx,
    );
    let meta_sub = if branch_hint.is_empty() {
        format!("{selector} · {} files", diffs.len())
    } else {
        format!("{selector} ({branch_hint}) · {} files", diffs.len())
    };
    let meta = div()
        .flex_shrink_0()
        .p(px(8.0))
        .rounded(px(4.0))
        .bg(color_to_hsla(p.sidebar_bg))
        .border_1()
        .border_color(border)
        .flex()
        .flex_col()
        .gap(px(3.0))
        .child(
            div()
                .text_sm()
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .text_color(fg)
                .child(message),
        )
        .child(div().text_xs().text_color(muted).child(meta_sub));

    let files_w = app
        .settings
        .layout_ratios
        .inspector_files_px
        .clamp(110.0, 560.0);
    let epoch = app.layout_reset_epoch;
    let body_content: gpui_kit::AnyElement = if hide_file_list {
        diff_box.into_any_element()
    } else {
        h_resizable(gpui_kit::SharedString::from(format!("si-split-{epoch}")))
            .on_resize(on_split_resize(cx.entity(), |sizes, lr| {
                sizes.first().is_some_and(|w| {
                    update_clamped(&mut lr.inspector_files_px, f32::from(*w), 110.0, 560.0)
                })
            }))
            .child(
                resizable_panel()
                    .size(px(files_w))
                    .size_range(px(110.0)..px(560.0))
                    .child(files_box),
            )
            .child(resizable_panel().child(diff_box))
            .into_any_element()
    };

    (
        format!("{} — {selector}", cat.t("pane.stashes")),
        0.0,
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .overflow_hidden()
            .child(meta)
            .child(
                div()
                    .flex_1()
                    .min_h(px(0.0))
                    .w_full()
                    .overflow_hidden()
                    .child(body_content),
            )
            .child(footer)
            .into_any_element(),
    )
}
