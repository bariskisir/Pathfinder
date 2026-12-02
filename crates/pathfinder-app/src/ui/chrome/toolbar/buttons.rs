use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::AppActionFn;
use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::{
    Context, Hsla, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder as _, px,
};
use pathfinder_core::PathFinderPalette;

#[derive(Clone, Copy)]
pub(super) struct ToolbarColors {
    pub fg: Hsla,
    pub muted: Hsla,
    pub border: Hsla,
    pub hover: Hsla,
    pub accent: Hsla,
    pub accent_hover: Hsla,
    pub accent_fg: Hsla,
    pub info_fg: Hsla,
    pub conflict_fg: Hsla,
    pub added_fg: Hsla,
    pub warn_fg: Hsla,
}

impl ToolbarColors {
    pub(super) fn from_palette(p: &PathFinderPalette) -> Self {
        Self {
            fg: color_to_hsla(p.sidebar_fg),
            muted: color_to_hsla(p.muted_fg),
            border: color_to_hsla(p.border),
            hover: color_to_hsla(p.list_hover_bg),
            accent: color_to_hsla(p.accent_blue),
            accent_hover: color_to_hsla(p.accent_blue_hover),
            accent_fg: color_to_hsla(p.accent_blue_fg),
            info_fg: color_to_hsla(p.info_fg),
            conflict_fg: color_to_hsla(p.git_conflict),
            added_fg: color_to_hsla(p.git_added),
            warn_fg: color_to_hsla(p.warning_fg),
        }
    }
}

pub(super) fn vsep(border: Hsla) -> impl IntoElement {
    div().w(px(1.0)).h(px(28.0)).mx(px(2.0)).bg(border)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn tb_btn_inner(
    id: &'static str,
    icon: IconName,
    label: String,
    tint: Hsla,
    enabled: bool,
    active: bool,
    c: &ToolbarColors,
    on_tap: AppActionFn,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement {
    let hover = c.hover;
    let accent_hover = c.accent_hover;
    div()
        .id(SharedString::from(format!("tb-{id}")))
        .debug_selector(move || format!("tb-{id}"))
        .min_w(px(38.0))
        .h(px(40.0))
        .px(px(5.0))
        .py(px(2.0))
        .rounded(px(4.0))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(2.0))
        .flex_shrink_0()
        .bg(if active {
            c.accent
        } else {
            gpui_kit::transparent_black()
        })
        .text_color(if active {
            c.accent_fg
        } else if enabled {
            c.fg
        } else {
            c.muted
        })
        .when(enabled, |el| {
            el.cursor_pointer()
                .hover(move |s| {
                    if active {
                        s.bg(accent_hover)
                    } else {
                        s.bg(hover)
                    }
                })
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.open_menu = None;
                    on_tap(this, window, cx);
                }))
        })
        .child(Icon::new(icon).size(px(15.0)).text_color(if active {
            c.accent_fg
        } else if enabled {
            tint
        } else {
            c.muted
        }))
        .child(
            div()
                .text_size(px(10.5))
                .whitespace_nowrap()
                .when(active, |el| {
                    el.font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .debug_selector(move || format!("tb-{id}-active"))
                })
                .child(label),
        )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn tb_btn(
    id: &'static str,
    icon: IconName,
    label: String,
    tint: Hsla,
    enabled: bool,
    c: &ToolbarColors,
    on_tap: AppActionFn,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement {
    tb_btn_inner(id, icon, label, tint, enabled, false, c, on_tap, cx)
}
