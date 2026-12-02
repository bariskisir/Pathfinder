use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::{pill_btn, special_header};
use gpui_kit::component::Sizable;
use gpui_kit::component::input::Textarea;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{Context, InteractiveElement, IntoElement, ParentElement, Styled, div, px};

/// 3-Pane Index Editor (HEAD | Editable Index | Local File).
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
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);

    let actions = div()
        .flex()
        .gap(px(6.0))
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

    let readonly_pane = |id: &'static str, title_text: String, text: String| {
        div()
            .flex_1()
            .h_full()
            .flex()
            .flex_col()
            .border_r_1()
            .border_color(border)
            .child(
                div()
                    .px(px(8.0))
                    .py(px(5.0))
                    .bg(color_to_hsla(p.sidebar_bg))
                    .border_b_1()
                    .border_color(border)
                    .text_xs()
                    .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                    .text_color(muted)
                    .child(title_text),
            )
            .child(
                div()
                    .id(id)
                    .flex_1()
                    .overflow_y_scrollbar()
                    .p(px(8.0))
                    .font_family("Consolas")
                    .text_xs()
                    .text_color(fg)
                    .child(text),
            )
    };

    div()
        .size_full()
        .flex()
        .flex_col()
        .bg(bg)
        .child(special_header(format!("{title} — {path}"), &p, actions))
        .child(
            div()
                .flex_1()
                .w_full()
                .flex()
                .child(readonly_pane(
                    "ie-head",
                    cat.t("index_editor.head_readonly").to_string(),
                    head.unwrap_or_else(|| cat.t("index_editor.not_in_head").to_string()),
                ))
                .child(
                    div()
                        .flex_1()
                        .h_full()
                        .flex()
                        .flex_col()
                        .border_r_1()
                        .border_color(border)
                        .child(
                            div()
                                .px(px(8.0))
                                .py(px(5.0))
                                .bg(color_to_hsla(p.sidebar_bg))
                                .border_b_1()
                                .border_color(border)
                                .text_xs()
                                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                .text_color(accent)
                                .child(cat.t("index_editor.staged_editable").to_string()),
                        )
                        .child(
                            div()
                                .flex_1()
                                .p(px(6.0))
                                .child(Textarea::new(&app.code_editor_input).small().h_full()),
                        ),
                )
                .child(readonly_pane(
                    "ie-wt",
                    cat.t("index_editor.local_readonly").to_string(),
                    worktree.unwrap_or_else(|| cat.t("index_editor.deleted_locally").to_string()),
                )),
        )
}
