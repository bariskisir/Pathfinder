mod header;

use crate::state::{GutterHoverActionKind, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::code_editor_pane::{
    render_readonly_code_pane, render_seamless_code_editor_pane,
};
use crate::ui::views::diff_gutter::{
    EditorTransferBtn, render_editor_transfer_gutter, render_gutter_hover_hint,
};
use crate::ui::views::{pill_btn, special_header};
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, Styled, div,
    prelude::FluentBuilder as _, px,
};

/// 3-Pane Index Editor (`HEAD` | `Editable Index` | `Working Tree`) matching File Compare
/// and Conflict Solver's unified flat visual design with `»` / `×` / `«` transfer gutters.
pub fn render_index_editor(
    app: &mut PathFinderApp,
    path: String,
    head: Option<String>,
    worktree: Option<String>,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let p = app.palette.clone();
    let cat = app.catalog.clone();
    let title = cat.t("view.index_editor_title").to_string();
    let bg = color_to_hsla(p.editor_bg);
    let muted = color_to_hsla(p.muted_fg);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);
    let mod_col = color_to_hsla(p.git_modified);
    let err_fg = color_to_hsla(p.error_fg);
    let show_ln = app.settings.show_line_numbers;
    let wrap = app.settings.diff_word_wrap;
    let hovered = app.hovered_gutter_block.clone();

    let head_raw = head.clone().unwrap_or_default();
    let wt_raw = worktree.clone().unwrap_or_default();
    let head_txt = head.unwrap_or_else(|| cat.t("index_editor.not_in_head").to_string());
    let wt_txt = worktree.unwrap_or_else(|| cat.t("index_editor.deleted_locally").to_string());

    let hover_hint =
        render_gutter_hover_hint(hovered.as_ref(), &["ie"], "ie-gutter-hover-hint", &p, &cat);

    let actions = div()
        .flex()
        .items_center()
        .gap(px(6.0))
        .when_some(hover_hint, gpui_kit::ParentElement::child)
        .child(pill_btn(
            "ie-save".into(),
            cat.t("index_editor.save_changes").to_string(),
            accent,
            accent_fg,
            cx.listener(|this, _, _, cx| this.save_index_editor(cx)),
        ))
        .child(pill_btn(
            "ie-close".into(),
            cat.t("common.close").to_string(),
            color_to_hsla(p.widget_bg),
            muted,
            cx.listener(|this, _, _, cx| this.close_special_view(cx)),
        ))
        .into_any_element();

    let left_gutter = render_editor_transfer_gutter(
        "ie",
        vec![
            EditorTransferBtn {
                id: "ie-copy-head-to-index",
                symbol: "»",
                fg: mod_col,
                hover_action: Some(GutterHoverActionKind::CopyAllLeftToRight),
                handler: Box::new(move |this, w, cx| {
                    let txt = head_raw.clone();
                    this.code_editor_input
                        .update(cx, |s, cx| s.set_value(txt, w, cx));
                    cx.notify();
                }),
            },
            EditorTransferBtn {
                id: "ie-clear-index",
                symbol: "×",
                fg: err_fg,
                hover_action: Some(GutterHoverActionKind::ClearEditor),
                handler: Box::new(|this, w, cx| {
                    this.code_editor_input
                        .update(cx, |s, cx| s.set_value("", w, cx));
                    cx.notify();
                }),
            },
        ],
        hovered.as_ref(),
        &p,
        cx,
    );

    let right_gutter = render_editor_transfer_gutter(
        "ie",
        vec![EditorTransferBtn {
            id: "ie-copy-wt-to-index",
            symbol: "«",
            fg: accent,
            hover_action: Some(GutterHoverActionKind::CopyAllRightToCenter),
            handler: Box::new(move |this, w, cx| {
                let txt = wt_raw.clone();
                this.code_editor_input
                    .update(cx, |s, cx| s.set_value(txt, w, cx));
                cx.notify();
            }),
        }],
        hovered.as_ref(),
        &p,
        cx,
    );

    div()
        .id("index-editor-view")
        .debug_selector(|| "index-editor-view".to_string())
        .size_full()
        .flex()
        .flex_col()
        .bg(bg)
        .child(special_header(format!("{title} — {path}"), &p, actions))
        .child(header::render_index_col_headers(&p, &cat))
        .child(
            div()
                .flex_1()
                .w_full()
                .overflow_hidden()
                .flex()
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .h_full()
                        .child(render_readonly_code_pane(
                            "ie-head",
                            &path,
                            &head_txt,
                            color_to_hsla(p.gutter_deleted),
                            show_ln,
                            wrap,
                            &p,
                        )),
                )
                .child(left_gutter)
                .child(render_seamless_code_editor_pane(
                    app,
                    "ie-index-editor",
                    accent,
                    show_ln,
                    &p,
                    cx,
                ))
                .child(right_gutter)
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .h_full()
                        .child(render_readonly_code_pane(
                            "ie-wt",
                            &path,
                            &wt_txt,
                            color_to_hsla(p.gutter_added),
                            show_ln,
                            wrap,
                            &p,
                        )),
                ),
        )
}
