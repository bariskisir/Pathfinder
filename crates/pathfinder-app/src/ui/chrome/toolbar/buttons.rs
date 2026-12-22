//! Desktop toolbar buttons, split-chevron styling, anchored dropdown triggers,
//! and semantic color tokens.

use super::dropdowns::render_toolbar_dropdown;
use crate::assets::AnyIcon;
use crate::state::PathFinderApp;
use crate::state::ToolbarDropdown;
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::AppActionFn;
use gpui_kit::Context;
use gpui_kit::Hsla;
use gpui_kit::InteractiveElement;
use gpui_kit::IntoElement;
use gpui_kit::MouseButton;
use gpui_kit::ParentElement;
use gpui_kit::SharedString;
use gpui_kit::StatefulInteractiveElement;
use gpui_kit::Styled;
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
    pub incoming_fg: Hsla,
    pub outgoing_fg: Hsla,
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
            incoming_fg: color_to_hsla(p.incoming_fg),
            outgoing_fg: color_to_hsla(p.outgoing_fg),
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
    pub icon: AnyIcon,
    pub label: String,
    pub tint: Hsla,
    pub enabled: bool,
    pub active: bool,
    pub dropdown: Option<ToolbarDropdown>,
    /// When true (e.g. `Git-Flow ▾`), clicking anywhere on the button toggles the dropdown.
    pub dropdown_only: bool,
}

pub(super) fn render_toolbar_btn(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    spec: ToolbarButtonSpec,
    c: &ToolbarColors,
    on_tap: AppActionFn,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let hover = c.hover;
    let accent_hover = c.accent_hover;
    let id = spec.id;
    let enabled = spec.enabled;
    let active = spec.active;
    let dd = spec.dropdown;
    let dropdown_only = spec.dropdown_only;
    let is_dd_open = dd.is_some() && app.open_toolbar_dropdown == dd;
    let dd_popup = dd
        .filter(|_| is_dd_open)
        .map(|kind| render_toolbar_dropdown(app, kind, p, cx));

    let label_el = if let Some(dd_kind) = dd {
        let mut lbl_row = div()
            .flex()
            .items_center()
            .gap(px(2.0))
            .text_size(rems(0.6875))
            .whitespace_nowrap()
            .when(active, |el| {
                el.font_weight(gpui_kit::FontWeight::SEMIBOLD)
                    .debug_selector(move || format!("tb-{id}-active"))
            })
            .child(spec.label);
        if dropdown_only {
            lbl_row = lbl_row.child(div().text_color(c.muted).child("▾"));
        } else {
            lbl_row = lbl_row.child(
                div()
                    .id(SharedString::from(format!("tb-{id}-dd")))
                    .debug_selector(move || format!("tb-{id}-dd"))
                    .px(px(3.0))
                    .py(px(1.0))
                    .rounded(px(3.0))
                    .text_color(if is_dd_open { c.accent } else { c.muted })
                    .when(enabled, |el| {
                        el.cursor_pointer()
                            .hover(move |s| s.bg(hover))
                            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                cx.stop_propagation();
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                let next = if this.open_toolbar_dropdown == Some(dd_kind) {
                                    None
                                } else {
                                    Some(dd_kind)
                                };
                                this.set_open_toolbar_dropdown(next, cx);
                            }))
                    })
                    .child("▾"),
            );
        }
        lbl_row.into_any_element()
    } else {
        div()
            .text_size(rems(0.6875))
            .whitespace_nowrap()
            .when(active, |el| {
                el.font_weight(gpui_kit::FontWeight::SEMIBOLD)
                    .debug_selector(move || format!("tb-{id}-active"))
            })
            .child(spec.label)
            .into_any_element()
    };

    let btn = div()
        .id(SharedString::from(format!("tb-{id}")))
        .debug_selector(move || format!("tb-{id}"))
        .min_w(rems(2.625))
        .h(rems(2.875))
        .px(rems(0.375))
        .py(rems(0.1875))
        .rounded(px(f32::from(p.control_radius_px)))
        .border_1()
        .border_color(if is_dd_open {
            c.accent
        } else {
            gpui_kit::transparent_black()
        })
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(rems(0.1875))
        .flex_shrink_0()
        .bg(if active {
            c.accent
        } else if is_dd_open {
            hover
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
                .when_some(dd, |el, dd_kind| {
                    el.on_mouse_down(
                        MouseButton::Right,
                        cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            let next = if this.open_toolbar_dropdown == Some(dd_kind) {
                                None
                            } else {
                                Some(dd_kind)
                            };
                            this.set_open_toolbar_dropdown(next, cx);
                        }),
                    )
                })
                .on_click(cx.listener(move |this, _, window, cx| {
                    if dropdown_only && let Some(dd_kind) = dd {
                        let next = if this.open_toolbar_dropdown == Some(dd_kind) {
                            None
                        } else {
                            Some(dd_kind)
                        };
                        this.set_open_toolbar_dropdown(next, cx);
                        return;
                    }
                    this.open_menu = None;
                    this.open_toolbar_dropdown = None;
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
        .child(label_el);

    if dd.is_some() {
        div()
            .relative()
            .flex_shrink_0()
            .child(btn)
            .when_some(dd_popup, gpui_kit::ParentElement::child)
            .into_any_element()
    } else {
        btn.into_any_element()
    }
}
