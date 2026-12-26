mod blocks;
mod editor_gutter;
mod hint;

pub(crate) use blocks::{SplitBlockAction, SplitBlockKind};
pub(crate) use editor_gutter::{EditorTransferBtn, render_editor_transfer_gutter};
pub(crate) use hint::render_gutter_hover_hint;

use crate::state::{HoveredGutterBlock, PathFinderApp};
use gpui_kit::{
    Context, Hsla, InteractiveElement, IntoElement, ParentElement, SharedString, StatefulInteractiveElement,
    Styled, div, px,
};

pub(crate) const DIFF_GUTTER_WIDTH: f32 = 92.0;
pub(crate) const DIFF_GUTTER_BTN_COL_W: f32 = 14.0;
pub(crate) const DIFF_GUTTER_CURVE_INSET: f32 = 31.0;
pub(crate) const CONFLICT_GUTTER_WIDTH: f32 = 60.0;

#[allow(clippy::too_many_arguments)]
pub(crate) fn gutter_icon_btn(
    id: String,
    symbol: &'static str,
    rest_fg: Hsla,
    hover_fg: Hsla,
    hover_info: Option<HoveredGutterBlock>,
    is_hovered: bool,
    on_click: impl Fn(&mut PathFinderApp, &mut Context<PathFinderApp>) + 'static,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let dbg_id = id.clone();
    let mut idle_ink = rest_fg;
    idle_ink.a = 0.84;
    let mut hover_tint = hover_fg;
    hover_tint.a = 0.14;

    let mut el = div()
        .id(SharedString::from(id))
        .debug_selector(move || dbg_id)
        .w(px(13.0))
        .h(px(14.0))
        .rounded(px(2.0))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .text_size(px(12.0))
        .line_height(px(14.0))
        .pb(px(1.0))
        .font_weight(gpui_kit::FontWeight::NORMAL)
        .text_color(if is_hovered { hover_fg } else { idle_ink })
        .hover(move |s| s.bg(hover_tint).text_color(hover_fg))
        .on_click(cx.listener(move |this, _, _, cx| {
            this.hovered_gutter_block = None;
            on_click(this, cx);
        }));

    if is_hovered {
        el = el.bg(hover_tint);
    }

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

#[allow(clippy::too_many_arguments)]
pub(crate) fn gutter_lane_btn(
    id: String,
    symbol: &'static str,
    rest_fg: Hsla,
    hover_fg: Hsla,
    hover_info: Option<HoveredGutterBlock>,
    is_hovered: bool,
    on_click: impl Fn(&mut PathFinderApp, &mut Context<PathFinderApp>) + 'static,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let dbg_id = id.clone();
    let mut idle_ink = rest_fg;
    idle_ink.a = 0.92;
    let mut hover_tint = hover_fg;
    hover_tint.a = 0.20;

    let mut el = div()
        .id(SharedString::from(id))
        .debug_selector(move || dbg_id)
        .w(px(DIFF_GUTTER_BTN_COL_W))
        .h_full()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .text_size(px(12.0))
        .line_height(px(12.0))
        .pb(px(1.0))
        .font_weight(gpui_kit::FontWeight::BOLD)
        .text_color(if is_hovered { hover_fg } else { idle_ink })
        .hover(move |s| s.bg(hover_tint).text_color(hover_fg))
        .on_click(cx.listener(move |this, _, _, cx| {
            this.hovered_gutter_block = None;
            on_click(this, cx);
        }));

    if is_hovered {
        el = el.bg(hover_tint);
    }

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
