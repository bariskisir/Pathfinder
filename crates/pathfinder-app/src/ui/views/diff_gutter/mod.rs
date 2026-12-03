mod blocks;
mod editor_gutter;
mod hint;

pub(crate) use blocks::{SplitBlockAction, SplitBlockKind};
pub(crate) use editor_gutter::{EditorTransferBtn, render_editor_transfer_gutter};
pub(crate) use hint::render_gutter_hover_hint;

use crate::state::{HoveredGutterBlock, PathFinderApp};
use gpui_kit::{
    Context, Hsla, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};

pub(crate) const DIFF_GUTTER_WIDTH: f32 = 48.0;

#[allow(clippy::too_many_arguments)]
pub(crate) fn gutter_icon_btn(
    id: String,
    symbol: &'static str,
    fg: Hsla,
    active_bg: Hsla,
    active_fg: Hsla,
    hover_info: Option<HoveredGutterBlock>,
    is_hovered: bool,
    on_click: impl Fn(&mut PathFinderApp, &mut Context<PathFinderApp>) + 'static,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let dbg_id = id.clone();
    let mut border_col = fg;
    border_col.a = if is_hovered { 0.95 } else { 0.45 };
    let mut rest_bg = fg;
    rest_bg.a = 0.14;

    let mut el = div()
        .id(SharedString::from(id))
        .debug_selector(move || dbg_id.clone())
        .w(px(18.0))
        .h(px(17.0))
        .rounded(px(3.0))
        .border_1()
        .border_color(border_col)
        .bg(if is_hovered { active_bg } else { rest_bg })
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .text_xs()
        .font_weight(gpui_kit::FontWeight::BOLD)
        .text_color(if is_hovered { active_fg } else { fg })
        .hover(move |s| s.bg(active_bg).text_color(active_fg))
        .on_click(cx.listener(move |this, _, _, cx| {
            this.hovered_gutter_block = None;
            on_click(this, cx);
        }));

    if let Some(info) = hover_info {
        let info_cmp = info.clone();
        el = el.on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
            if *hovered {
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

    el.child(symbol).into_any_element()
}
