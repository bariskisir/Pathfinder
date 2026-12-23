use super::*;

fn framed_pane_header(
    title: String,
    dirty_dot: Option<gpui_kit::Hsla>,
    p: &PathFinderPalette,
) -> impl IntoElement {
    let fg = color_to_hsla(p.editor_fg);
    let border = color_to_hsla(p.border);
    let field_bg = color_to_hsla(p.editor_bg);

    div()
        .flex_1()
        .min_w(px(0.0))
        .h(px(22.0))
        .px(px(8.0))
        .bg(field_bg)
        .border_1()
        .border_color(border)
        .rounded(px(f32::from(p.control_radius_px)))
        .flex()
        .items_center()
        .gap(px(6.0))
        .overflow_hidden()
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .overflow_hidden()
                .whitespace_nowrap()
                .text_xs()
                .text_color(fg)
                .child(title),
        )
        .when_some(dirty_dot, |el, col| el.child(div().w(px(6.0)).h(px(6.0)).rounded(px(3.0)).bg(col)))
}

pub(crate) fn render_index_col_headers(
    data: &IndexEditorViewData,
    dirty: bool,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let panel_bg = color_to_hsla(p.panel_bg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let mod_col = color_to_hsla(p.git_modified);
    let err_fg = color_to_hsla(p.error_fg);
    let hover = color_to_hsla(p.list_hover_bg);

    let head_raw = data.head_raw.clone();
    let wt_raw = data.wt_raw.clone();

    let hdr_btn = |id: &'static str, sym: &'static str, fg: gpui_kit::Hsla| {
        div()
            .id(id)
            .debug_selector(move || id.to_string())
            .w(px(12.0))
            .h(px(20.0))
            .rounded(px(2.0))
            .cursor_pointer()
            .flex()
            .items_center()
            .justify_center()
            .text_size(rems(0.6875))
            .font_weight(FontWeight::BOLD)
            .text_color(fg)
            .hover(move |s| s.bg(hover))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(sym)
    };

    let left_hdr_actions = div()
        .w(px(IE_GUTTER_WIDTH))
        .h_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(1.0))
        .child(hdr_btn("ie-copy-head-to-index", "»", mod_col).on_click(cx.listener(move |this, _, w, cx| {
            this.index_editor_set_full_text(head_raw.clone(), w, cx);
        })))
        .child(hdr_btn("ie-clear-index", "×", err_fg).on_click(cx.listener(|this, _, w, cx| {
            this.index_editor_set_full_text(String::new(), w, cx);
        })));

    let right_hdr_actions =
        div().w(px(IE_GUTTER_WIDTH)).h_full().flex_shrink_0().flex().items_center().justify_center().child(
            hdr_btn("ie-copy-wt-to-index", "«", accent).on_click(cx.listener(move |this, _, w, cx| {
                this.index_editor_set_full_text(wt_raw.clone(), w, cx);
            })),
        );

    let _ = (GutterHoverActionKind::CopyAllLeftToRight, render_gutter_hover_hint);

    div()
        .h(px(30.0))
        .w_full()
        .flex_shrink_0()
        .pl(px(4.0))
        .pr(px(OVERVIEW_RULER_WIDTH + 12.0))
        .bg(panel_bg)
        .border_b_1()
        .border_color(border)
        .flex()
        .items_center()
        .child(framed_pane_header(cat.t("index_editor.repo_head").to_string(), None, p))
        .child(left_hdr_actions)
        .child(framed_pane_header(cat.t("index_editor.index_pane").to_string(), dirty.then_some(accent), p))
        .child(right_hdr_actions)
        .child(framed_pane_header(cat.t("index_editor.working_tree_pane").to_string(), None, p))
}
