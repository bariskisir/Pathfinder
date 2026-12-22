use crate::assets::PathfinderIcon;
use crate::state::{ColumnResizeTarget, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use gpui_kit::assets::IconName;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::{
    AnyElement, Context, Entity, Hsla, Image, ImageFormat, InteractiveElement, IntoElement,
    MouseButton, MouseDownEvent, ParentElement, SharedString, StatefulInteractiveElement, Styled,
    Window, div, px, rems,
};
use pathfinder_core::PathFinderPalette;
use std::sync::{Arc, OnceLock};

pub type AppActionFn = Box<dyn Fn(&mut PathFinderApp, &mut Window, &mut Context<PathFinderApp>)>;
pub type AppCtxFn = Box<dyn Fn(&mut PathFinderApp, &mut Context<PathFinderApp>)>;

static APP_LOGO_IMAGE: OnceLock<Arc<Image>> = OnceLock::new();

/// Embedded PathFinder PNG emblem shared across the Welcome screen and About dialog.
pub fn app_logo_image() -> Arc<Image> {
    APP_LOGO_IMAGE
        .get_or_init(|| {
            let bytes = include_bytes!("../../../../build/icon.png").to_vec();
            Arc::new(Image::from_bytes(ImageFormat::Png, bytes))
        })
        .clone()
}

pub fn icon_sm(name: IconName, color: Hsla) -> impl IntoElement + use<> {
    Icon::new(name).size(rems(0.875)).text_color(color)
}

pub fn icon_xs(name: IconName, color: Hsla) -> impl IntoElement + use<> {
    Icon::new(name).size(rems(0.75)).text_color(color)
}

/// Renders one of Pathfinder's bundled Tabler / Simple Icons SVGs tinted via `currentColor`.
pub fn pf_icon(icon: PathfinderIcon, size_px: f32, color: Hsla) -> impl IntoElement + use<> {
    Icon::new(icon).size(px(size_px)).text_color(color)
}

pub fn modal_field(
    label: impl Into<SharedString>,
    input: &Entity<InputState>,
    muted: Hsla,
) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .child(div().text_xs().text_color(muted).child(label.into()))
        .child(Input::new(input).small())
        .into_any_element()
}

/// Modal input row paired with an async native OS `Browse...` button.
pub fn modal_path_field(
    label: impl Into<SharedString>,
    input: &Entity<InputState>,
    browse_id: &'static str,
    browse_label: impl Into<SharedString>,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
    on_browse: AppActionFn,
) -> AnyElement {
    let muted = color_to_hsla(p.muted_fg);
    let btn_bg = color_to_hsla(p.widget_bg);
    let border = color_to_hsla(p.border);
    let fg = color_to_hsla(p.editor_fg);
    let hover = color_to_hsla(p.list_hover_bg);

    div()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .child(div().text_xs().text_color(muted).child(label.into()))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .child(div().flex_1().child(Input::new(input).small()))
                .child(
                    div()
                        .id(browse_id)
                        .debug_selector(move || browse_id.to_string())
                        .px(px(10.0))
                        .py(px(4.0))
                        .rounded(px(f32::from(p.control_radius_px)))
                        .bg(btn_bg)
                        .border_1()
                        .border_color(border)
                        .text_xs()
                        .text_color(fg)
                        .cursor_pointer()
                        .hover(move |s| s.bg(hover))
                        .on_click(cx.listener(move |this, _, w, cx| on_browse(this, w, cx)))
                        .child(browse_label.into()),
                ),
        )
        .into_any_element()
}

pub fn primary_btn(
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
    on_click: AppActionFn,
) -> AnyElement {
    let accent = color_to_hsla(p.accent_blue);
    let hover = color_to_hsla(p.accent_blue_hover);
    let accent_fg = color_to_hsla(p.accent_blue_fg);
    let radius = px(f32::from(p.control_radius_px));
    let id_shared: SharedString = id.into();
    let dbg_id = id_shared.to_string();
    div()
        .id(id_shared)
        .debug_selector(move || dbg_id)
        .px(px(12.0))
        .py(px(5.0))
        .rounded(radius)
        .bg(accent)
        .text_color(accent_fg)
        .text_xs()
        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
        .on_click(cx.listener(move |this, _, w, cx| on_click(this, w, cx)))
        .child(label.into())
        .into_any_element()
}

pub fn secondary_btn(
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
    on_click: AppActionFn,
) -> AnyElement {
    let btn_bg = color_to_hsla(p.widget_bg);
    let hover = color_to_hsla(p.list_hover_bg);
    let border = color_to_hsla(p.border);
    let fg = color_to_hsla(p.editor_fg);
    let radius = px(f32::from(p.control_radius_px));
    let id_shared: SharedString = id.into();
    let dbg_id = id_shared.to_string();
    div()
        .id(id_shared)
        .debug_selector(move || dbg_id)
        .px(px(10.0))
        .py(px(5.0))
        .rounded(radius)
        .bg(btn_bg)
        .border_1()
        .border_color(border)
        .text_color(fg)
        .text_xs()
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
        .on_click(cx.listener(move |this, _, w, cx| on_click(this, w, cx)))
        .child(label.into())
        .into_any_element()
}

pub fn danger_btn(
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
    on_click: AppActionFn,
) -> AnyElement {
    let err_bg = color_to_hsla(p.error_fg);
    let fg = color_to_hsla(p.accent_blue_fg);
    let radius = px(f32::from(p.control_radius_px));
    let id_shared: SharedString = id.into();
    let dbg_id = id_shared.to_string();
    div()
        .id(id_shared)
        .debug_selector(move || dbg_id)
        .px(px(12.0))
        .py(px(5.0))
        .rounded(radius)
        .bg(err_bg)
        .text_color(fg)
        .text_xs()
        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
        .cursor_pointer()
        .on_click(cx.listener(move |this, _, w, cx| on_click(this, w, cx)))
        .child(label.into())
        .into_any_element()
}

/// Interactive Excel-like vertical column-resize divider placed between table header columns.
pub fn col_resize_handle(
    id: &'static str,
    target: ColumnResizeTarget,
    active_drag: bool,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> AnyElement {
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let line_col = if active_drag { accent } else { border };

    div()
        .id(id)
        .debug_selector(move || id.to_string())
        .w(px(7.0))
        .h_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .cursor_col_resize()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, evt: &MouseDownEvent, _, cx| {
                cx.stop_propagation();
                this.start_column_resize(target, f32::from(evt.position.x), cx);
            }),
        )
        .on_click(|_, _, cx| cx.stop_propagation())
        .child(
            div()
                .w(if active_drag { px(2.0) } else { px(1.0) })
                .h(px(12.0))
                .bg(line_col),
        )
        .into_any_element()
}
