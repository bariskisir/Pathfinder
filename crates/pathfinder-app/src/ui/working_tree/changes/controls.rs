use super::actions::render_trailing_actions;
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, prelude::FluentBuilder as _, px,
};
use pathfinder_core::{Catalog, DiffViewMode, PathFinderPalette};
use pathfinder_git::DiffScope;

#[allow(clippy::too_many_arguments)]
pub(super) fn render_changes_controls(
    scope: &DiffScope,
    has_stash_preview: bool,
    diff_mode: DiffViewMode,
    diff_compact: bool,
    word_wrap: bool,
    ignore_ws: bool,
    ctx_lines: u32,
    file_eol: Option<&'static str>,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);
    let widget_bg = color_to_hsla(p.widget_bg);

    let scope_pill = |id: &'static str, label: String, target: DiffScope| {
        let on = *scope == target && !has_stash_preview;
        div()
            .id(id)
            .debug_selector(move || id.to_string())
            .px(px(5.0))
            .py(px(2.0))
            .rounded(px(3.0))
            .cursor_pointer()
            .text_xs()
            .whitespace_nowrap()
            .bg(if on { accent } else { widget_bg })
            .text_color(if on { accent_fg } else { muted })
            .on_click(cx.listener(move |this, _, _, cx| this.set_diff_scope(target.clone(), cx)))
            .child(label)
    };

    div()
        .flex()
        .items_center()
        .flex_shrink_0()
        .gap(px(3.0))
        .child(scope_pill(
            "sc-wt-idx",
            t("changes.wt_index"),
            DiffScope::WorkingTreeVsIndex,
        ))
        .child(scope_pill(
            "sc-idx-hd",
            t("changes.index_head"),
            DiffScope::IndexVsHead,
        ))
        .child(scope_pill(
            "sc-wt-hd",
            t("changes.wt_head"),
            DiffScope::WorkingTreeVsHead,
        ))
        .child(
            div()
                .id("diff-mode-toggle")
                .debug_selector(|| "diff-mode-toggle".to_string())
                .px(px(5.0))
                .py(px(2.0))
                .rounded(px(3.0))
                .cursor_pointer()
                .text_xs()
                .whitespace_nowrap()
                .bg(if diff_mode == DiffViewMode::Split {
                    accent
                } else {
                    widget_bg
                })
                .text_color(if diff_mode == DiffViewMode::Split {
                    accent_fg
                } else {
                    fg
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    let next = if diff_mode == DiffViewMode::Unified {
                        DiffViewMode::Split
                    } else {
                        DiffViewMode::Unified
                    };
                    this.toggle_diff_view_mode(next, cx);
                }))
                .child(if diff_mode == DiffViewMode::Unified {
                    t("changes.unified")
                } else {
                    t("changes.split")
                }),
        )
        .child(
            div()
                .id("diff-compact-btn")
                .debug_selector(|| "diff-compact-btn".to_string())
                .px(px(5.0))
                .py(px(2.0))
                .rounded(px(3.0))
                .cursor_pointer()
                .text_xs()
                .whitespace_nowrap()
                .bg(if diff_compact { accent } else { widget_bg })
                .text_color(if diff_compact { accent_fg } else { fg })
                .on_click(cx.listener(|this, _, _, cx| this.toggle_diff_compact(cx)))
                .child(if diff_compact {
                    t("changes.compact")
                } else {
                    t("changes.full_file")
                }),
        )
        .child(
            div()
                .id("diff-wrap-btn")
                .debug_selector(|| "diff-wrap-btn".to_string())
                .px(px(5.0))
                .py(px(2.0))
                .rounded(px(3.0))
                .cursor_pointer()
                .text_xs()
                .whitespace_nowrap()
                .bg(if word_wrap { accent } else { widget_bg })
                .text_color(if word_wrap { accent_fg } else { muted })
                .on_click(cx.listener(|this, _, _, cx| this.toggle_diff_word_wrap(cx)))
                .child(t("changes.word_wrap")),
        )
        .when(diff_compact, |el| {
            el.child(
                div()
                    .id("diff-ctx-btn")
                    .debug_selector(|| "diff-ctx-btn".to_string())
                    .px(px(4.0))
                    .py(px(2.0))
                    .rounded(px(3.0))
                    .cursor_pointer()
                    .text_xs()
                    .whitespace_nowrap()
                    .bg(widget_bg)
                    .text_color(muted)
                    .on_click(cx.listener(|this, _, _, cx| this.cycle_diff_context_lines(cx)))
                    .child(format!("U{ctx_lines}")),
            )
        })
        .child(
            div()
                .id("diff-ws-btn")
                .debug_selector(|| "diff-ws-btn".to_string())
                .px(px(5.0))
                .py(px(2.0))
                .rounded(px(3.0))
                .cursor_pointer()
                .text_xs()
                .whitespace_nowrap()
                .bg(if ignore_ws { accent } else { widget_bg })
                .text_color(if ignore_ws { accent_fg } else { muted })
                .on_click(cx.listener(|this, _, _, cx| this.toggle_ignore_whitespace(cx)))
                .child(t("changes.ignore_ws")),
        )
        .child(render_trailing_actions(file_eol, p, cat, cx))
        .into_any_element()
}
