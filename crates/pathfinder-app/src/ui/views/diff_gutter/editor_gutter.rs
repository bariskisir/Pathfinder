use super::{DIFF_GUTTER_WIDTH, UI_GLYPH_FONT};
use crate::state::{GutterHoverActionKind, HoveredGutterBlock, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use gpui_kit::{
    Context, Hsla, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use pathfinder_core::PathFinderPalette;

pub(crate) type EditorTransferHandler =
    Box<dyn Fn(&mut PathFinderApp, &mut Window, &mut Context<PathFinderApp>)>;

pub(crate) struct EditorTransferBtn {
    pub id: &'static str,
    pub symbol: &'static str,
    pub fg: Hsla,
    pub hover_action: Option<GutterHoverActionKind>,
    pub handler: EditorTransferHandler,
}

/// Renders a slim vertical transfer gutter (`»`, `«`, `×`) between panes in editable views.
pub(crate) fn render_editor_transfer_gutter(
    prefix: &'static str,
    buttons: Vec<EditorTransferBtn>,
    hovered: Option<&HoveredGutterBlock>,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let border = color_to_hsla(p.border);
    let bg = color_to_hsla(p.editor_bg);
    let mut idle_ink = color_to_hsla(p.editor_fg);
    idle_ink.a = 0.84;

    let mut col = div()
        .w(px(DIFF_GUTTER_WIDTH))
        .h_full()
        .flex_shrink_0()
        .bg(bg)
        .border_x_1()
        .border_color(border)
        .py(px(8.0))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(4.0));

    for (idx, btn) in buttons.into_iter().enumerate() {
        let id = btn.id;
        let hover_fg = btn.fg;
        let handler = btn.handler;
        let is_hovered = btn.hover_action.is_some_and(|act| {
            hovered.is_some_and(|h| h.prefix == prefix && h.block_id == idx && h.action == act)
        });
        let mut hover_tint = hover_fg;
        hover_tint.a = 0.14;

        let mut item = div()
            .id(SharedString::from(id))
            .debug_selector(move || id.to_string())
            .w(px(20.0))
            .h(px(18.0))
            .rounded(px(2.0))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .font_family(UI_GLYPH_FONT)
            .text_sm()
            .line_height(px(18.0))
            .font_weight(gpui_kit::FontWeight::NORMAL)
            .text_color(if is_hovered { hover_fg } else { idle_ink })
            .hover(move |s| s.bg(hover_tint).text_color(hover_fg))
            .on_click(cx.listener(move |this, _, w, cx| {
                this.hovered_gutter_block = None;
                handler(this, w, cx);
            }));

        if is_hovered {
            item = item.bg(hover_tint);
        }

        if let Some(act) = btn.hover_action {
            let info = HoveredGutterBlock {
                prefix,
                block_id: idx,
                action: act,
                line_count: 1,
            };
            let info_cmp = info.clone();
            item = item.on_hover(cx.listener(move |this, is_in: &bool, _, cx| {
                if *is_in {
                    if this.hovered_gutter_block.as_ref() != Some(&info) {
                        this.hovered_gutter_block = Some(info.clone());
                        cx.notify();
                    }
                } else if this.hovered_gutter_block.as_ref() == Some(&info_cmp) {
                    this.hovered_gutter_block = None;
                    cx.notify();
                }
            }));
        }

        col = col.child(item.child(btn.symbol));
    }
    col.into_any_element()
}
