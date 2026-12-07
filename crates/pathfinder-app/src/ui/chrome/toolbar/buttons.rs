//! Desktop toolbar buttons, split-chevron styling, and semantic color tokens.

use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::AppActionFn;
use gpui_kit::Context;
use gpui_kit::Hsla;
use gpui_kit::InteractiveElement;
use gpui_kit::IntoElement;
use gpui_kit::ParentElement;
use gpui_kit::SharedString;
use gpui_kit::StatefulInteractiveElement;
use gpui_kit::Styled;
use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::div;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::px;
use gpui_kit::rems;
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
    div().w(px(1.0)).h(rems(2.0)).mx(rems(0.25)).bg(border)
}

pub(super) fn cluster_gap() -> impl IntoElement {
    div().w(rems(0.625)).flex_shrink_0()
}

pub(super) struct ToolbarButtonSpec {
    pub id: &'static str,
    pub icon: IconName,
    pub label: String,
    pub tint: Hsla,
    pub enabled: bool,
    pub active: bool,
    pub has_dropdown: bool,
}

pub(super) fn render_toolbar_btn(
    spec: ToolbarButtonSpec,
    c: &ToolbarColors,
    on_tap: AppActionFn,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement {
    let hover = c.hover;
    let accent_hover = c.accent_hover;
    let id = spec.id;
    let enabled = spec.enabled;
    let active = spec.active;
    let label_text = if spec.has_dropdown {
        format!("{} ▾", spec.label)
    } else {
        spec.label
    };

    div()
        .id(SharedString::from(format!("tb-{id}")))
        .debug_selector(move || format!("tb-{id}"))
        .min_w(rems(2.625))
        .h(rems(2.875))
        .px(rems(0.375))
        .py(rems(0.1875))
        .rounded(px(4.0))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(rems(0.1875))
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
        .child(
            Icon::new(spec.icon)
                .size(rems(1.0625))
                .text_color(if active {
                    c.accent_fg
                } else if enabled {
                    spec.tint
                } else {
                    c.muted
                }),
        )
        .child(
            div()
                .text_size(rems(0.6875))
                .whitespace_nowrap()
                .when(active, |el| {
                    el.font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .debug_selector(move || format!("tb-{id}-active"))
                })
                .child(label_text),
        )
}
