use super::DIFF_GUTTER_WIDTH;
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
    let bg = color_to_hsla(p.sidebar_bg);
    let dark_ink: Hsla = gpui_kit::rgb(0x111111).into();
    let white: Hsla = gpui_kit::rgb(0xFFFFFF).into();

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
        .gap(px(6.0));

    for (idx, btn) in buttons.into_iter().enumerate() {
        let id = btn.id;
        let fg = btn.fg;
        let handler = btn.handler;
        let is_hovered = btn.hover_action.is_some_and(|act| {
            hovered.is_some_and(|h| h.prefix == prefix && h.block_id == idx && h.action == act)
        });
        let active_fg = match btn.hover_action {
            Some(GutterHoverActionKind::CopyAllLeftToRight) => dark_ink,
            _ => white,
        };
        let mut rest_bg = fg;
        rest_bg.a = 0.12;
        let mut bdr = fg;
        bdr.a = if is_hovered { 0.95 } else { 0.45 };

        let mut item = div()
            .id(SharedString::from(id))
            .debug_selector(move || id.to_string())
            .w(px(26.0))
            .h(px(22.0))
            .rounded(px(4.0))
            .border_1()
            .border_color(bdr)
            .bg(if is_hovered { fg } else { rest_bg })
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .text_xs()
            .font_weight(gpui_kit::FontWeight::BOLD)
            .text_color(if is_hovered { active_fg } else { fg })
            .hover(move |s| s.bg(fg).text_color(active_fg))
            .on_click(cx.listener(move |this, _, w, cx| {
                this.hovered_gutter_block = None;
                handler(this, w, cx);
            }));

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
