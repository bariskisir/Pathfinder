use crate::state::{GutterHoverActionKind, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::code_editor_pane::{
    render_readonly_code_pane, render_seamless_code_editor_pane,
};
use crate::ui::views::diff_gutter::{EditorTransferBtn, render_editor_transfer_gutter};
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::PathFinderPalette;
use pathfinder_git::ConflictDocument;

/// Compact bar shown when multiple files are conflicted so the user can jump directly
/// between conflicted files without leaving the Conflict Solver.
pub(super) fn render_conflict_files_bar(
    current_path: &str,
    conflict_paths: &[String],
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> Option<gpui_kit::AnyElement> {
    if conflict_paths.len() <= 1 {
        return None;
    }
    let panel_bg = color_to_hsla(p.panel_bg);
    let border = color_to_hsla(p.border);
    let widget_bg = color_to_hsla(p.widget_bg);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);
    let fg = color_to_hsla(p.editor_fg);

    let mut strip = div()
        .id("cs-files-bar")
        .debug_selector(|| "cs-files-bar".to_string())
        .h(px(28.0))
        .w_full()
        .px(px(10.0))
        .flex()
        .items_center()
        .gap(px(5.0))
        .overflow_hidden()
        .bg(panel_bg)
        .border_b_1()
        .border_color(border);

    for (idx, path) in conflict_paths.iter().enumerate() {
        let active = path == current_path;
        let target = path.clone();
        let label = path.rsplit('/').next().unwrap_or(path).to_string();
        strip = strip.child(
            div()
                .id(SharedString::from(format!("cs-file-{idx}")))
                .debug_selector(move || format!("cs-file-{idx}"))
                .px(px(7.0))
                .py(px(2.0))
                .rounded(px(3.0))
                .cursor_pointer()
                .text_xs()
                .whitespace_nowrap()
                .bg(if active { accent } else { widget_bg })
                .text_color(if active { accent_fg } else { fg })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.open_conflict_solver(Some(target.clone()), cx);
                }))
                .child(label),
        );
    }

    Some(strip.into_any_element())
}

/// 3-pane manual result editor (`Ours` | `» ×` | `Editable Result` | `«` | `Theirs`)
/// with unified flat code-editor visual styling matching the surrounding panes.
pub(super) fn render_manual_edit_body(
    app: &PathFinderApp,
    doc: &ConflictDocument,
    word_wrap: bool,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let bg = color_to_hsla(p.editor_bg);
    let err_fg = color_to_hsla(p.error_fg);
    let accent = color_to_hsla(p.accent_blue);
    let show_line_numbers = app.settings.show_line_numbers;
    let ours = doc.ours_text.as_deref().unwrap_or("").to_string();
    let theirs = doc.theirs_text.as_deref().unwrap_or("").to_string();
    let ours_copy = ours.clone();
    let theirs_copy = theirs.clone();

    let hovered = app.hovered_gutter_block.as_ref();
    let left_gutter = render_editor_transfer_gutter(
        "cs_ed",
        vec![
            EditorTransferBtn {
                id: "cs-edit-copy-ours",
                symbol: "»",
                fg: accent,
                hover_action: Some(GutterHoverActionKind::ConflictUseOurs),
                handler: Box::new(move |this, window, cx| {
                    let txt = ours_copy.clone();
                    this.code_editor_input
                        .update(cx, |s, cx| s.set_value(txt, window, cx));
                    cx.notify();
                }),
            },
            EditorTransferBtn {
                id: "cs-edit-clear-result",
                symbol: "×",
                fg: err_fg,
                hover_action: Some(GutterHoverActionKind::ClearEditor),
                handler: Box::new(|this, window, cx| {
                    this.code_editor_input
                        .update(cx, |s, cx| s.set_value("", window, cx));
                    cx.notify();
                }),
            },
        ],
        hovered,
        p,
        cx,
    );

    let right_gutter = render_editor_transfer_gutter(
        "cs_ed",
        vec![EditorTransferBtn {
            id: "cs-edit-copy-theirs",
            symbol: "«",
            fg: color_to_hsla(p.graph_ref_remote),
            hover_action: Some(GutterHoverActionKind::ConflictUseTheirs),
            handler: Box::new(move |this, window, cx| {
                let txt = theirs_copy.clone();
                this.code_editor_input
                    .update(cx, |s, cx| s.set_value(txt, window, cx));
                cx.notify();
            }),
        }],
        hovered,
        p,
        cx,
    );

    div()
        .id("cs-manual-edit-body")
        .debug_selector(|| "cs-manual-edit-body".to_string())
        .flex_1()
        .w_full()
        .overflow_hidden()
        .flex()
        .bg(bg)
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .h_full()
                .flex()
                .flex_col()
                .child(render_readonly_code_pane(
                    "cs-edit-ours-scroll",
                    &doc.path,
                    &ours,
                    color_to_hsla(p.merge_current_header_bg),
                    show_line_numbers,
                    word_wrap,
                    p,
                )),
        )
        .child(left_gutter)
        .child(render_seamless_code_editor_pane(
            app,
            "cs-result-editor",
            accent,
            show_line_numbers,
            p,
            cx,
        ))
        .child(right_gutter)
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .h_full()
                .flex()
                .flex_col()
                .child(render_readonly_code_pane(
                    "cs-edit-theirs-scroll",
                    &doc.path,
                    &theirs,
                    color_to_hsla(p.graph_ref_remote),
                    show_line_numbers,
                    word_wrap,
                    p,
                )),
        )
        .into_any_element()
}
