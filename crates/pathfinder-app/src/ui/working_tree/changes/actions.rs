use crate::state::{PathFinderApp, ToastKind};
use crate::theme_bridge::color_to_hsla;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, prelude::FluentBuilder as _, px,
};
use pathfinder_core::{Catalog, PathFinderPalette};
use pathfinder_git::DiffLineKind;

pub(super) fn render_trailing_actions(
    file_eol: Option<&'static str>,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let widget_bg = color_to_hsla(p.widget_bg);

    div()
        .flex()
        .items_center()
        .flex_shrink_0()
        .gap(px(3.0))
        .when_some(file_eol, |el, eol| {
            let eol_color = if eol == "Mixed" {
                color_to_hsla(p.git_modified)
            } else {
                muted
            };
            el.child(
                div()
                    .px(px(4.0))
                    .py(px(2.0))
                    .rounded(px(3.0))
                    .bg(widget_bg)
                    .text_xs()
                    .whitespace_nowrap()
                    .text_color(eol_color)
                    .child(eol),
            )
        })
        .child(
            div()
                .id("diff-copy-btn")
                .debug_selector(|| "diff-copy-btn".to_string())
                .px(px(5.0))
                .py(px(2.0))
                .rounded(px(3.0))
                .cursor_pointer()
                .text_xs()
                .whitespace_nowrap()
                .bg(widget_bg)
                .text_color(fg)
                .on_click(cx.listener(|this, _, _, cx| {
                    if let Some(fd) = this.active_tab().and_then(|t| t.current_diffs.first()) {
                        let mut text = String::new();
                        for h in &fd.hunks {
                            text.push_str(&h.header);
                            text.push('\n');
                            for l in &h.lines {
                                match l.kind {
                                    DiffLineKind::Addition => text.push('+'),
                                    DiffLineKind::Deletion => text.push('-'),
                                    DiffLineKind::Context => text.push(' '),
                                    DiffLineKind::NoNewline => {}
                                }
                                text.push_str(&l.content);
                                text.push('\n');
                            }
                        }
                        cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(text));
                        let msg = this.t("toast.copied_diff").to_string();
                        this.notify_toast(ToastKind::Info, msg, cx);
                    }
                }))
                .child(t("common.copy")),
        )
        .child(
            div()
                .id("diff-idx-ed")
                .debug_selector(|| "diff-idx-ed".to_string())
                .px(px(5.0))
                .py(px(2.0))
                .rounded(px(3.0))
                .cursor_pointer()
                .text_xs()
                .whitespace_nowrap()
                .bg(widget_bg)
                .text_color(fg)
                .on_click(cx.listener(|this, _, w, cx| this.open_index_editor(w, cx)))
                .child(t("changes.index_editor")),
        )
        .child(
            div()
                .id("diff-open-compare-btn")
                .debug_selector(|| "diff-open-compare-btn".to_string())
                .px(px(5.0))
                .py(px(2.0))
                .rounded(px(3.0))
                .cursor_pointer()
                .text_xs()
                .whitespace_nowrap()
                .bg(widget_bg)
                .text_color(fg)
                .on_click(cx.listener(|this, _, _, cx| this.open_file_compare(None, cx)))
                .child(t("compare.btn")),
        )
}

/// Prominent conflict action strip shown inside the Changes pane when the selected
/// file has unresolved merge conflicts.
pub(super) fn render_conflict_file_strip(
    path: String,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let t = |k: &str| cat.t(k).to_string();
    let warn_bg = color_to_hsla(p.status_bar_warning_bg);
    let warn_fg = color_to_hsla(p.status_bar_warning_fg);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);
    let widget_bg = color_to_hsla(p.editor_bg);
    let fg = color_to_hsla(p.editor_fg);

    div()
        .id("changes-conflict-strip")
        .debug_selector(|| "changes-conflict-strip".to_string())
        .w_full()
        .px(px(8.0))
        .py(px(5.0))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .bg(warn_bg)
        .text_color(warn_fg)
        .text_xs()
        .child(
            div()
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .child(format!("⚠ {}", t("conflict.file_banner"))),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(5.0))
                .child(
                    div()
                        .id("changes-open-conflict-solver")
                        .debug_selector(|| "changes-open-conflict-solver".to_string())
                        .px(px(8.0))
                        .py(px(2.0))
                        .rounded(px(3.0))
                        .cursor_pointer()
                        .bg(accent)
                        .text_color(accent_fg)
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.open_conflict_solver(Some(path.clone()), cx);
                        }))
                        .child(t("banner.open_conflict_solver")),
                )
                .child(
                    div()
                        .id("changes-resolve-ours")
                        .px(px(7.0))
                        .py(px(2.0))
                        .rounded(px(3.0))
                        .cursor_pointer()
                        .bg(widget_bg)
                        .text_color(fg)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.resolve_selected_conflict_side(false, cx);
                        }))
                        .child(t("conflict.take_ours")),
                )
                .child(
                    div()
                        .id("changes-resolve-theirs")
                        .px(px(7.0))
                        .py(px(2.0))
                        .rounded(px(3.0))
                        .cursor_pointer()
                        .bg(widget_bg)
                        .text_color(fg)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.resolve_selected_conflict_side(true, cx);
                        }))
                        .child(t("conflict.take_theirs")),
                ),
        )
}
