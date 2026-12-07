use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::AppCtxFn;
use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::{
    AnyElement, Context, FontWeight, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder as _, px,
};
use pathfinder_core::PathFinderPalette;

/// Declarative tab item rendered on the left side of a panel header bar.
pub(crate) struct PaneTabSpec {
    pub id: &'static str,
    pub label: String,
    pub active: bool,
    pub on_select: Option<AppCtxFn>,
    pub on_close: Option<AppCtxFn>,
}

/// Renders a crisp docked panel header bar:
/// - Left: one or more panel tabs (`Title` + optional `×` close button + 2px active top accent bar)
/// - Right: optional inline filter/control cluster + optional `≡` menu button
pub(crate) fn render_pane_tab_header(
    tabs: Vec<PaneTabSpec>,
    focused: bool,
    right_slot: Option<AnyElement>,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let panel_bg = color_to_hsla(p.panel_bg);
    let active_tab_bg = color_to_hsla(p.editor_bg);
    let fg = color_to_hsla(p.tab_active_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let hover = color_to_hsla(p.list_hover_bg);

    let mut left_tabs = div().h_full().flex().items_center().flex_shrink_0();

    for tab in tabs {
        let is_active = tab.active;
        let id = tab.id;
        let close_id = SharedString::from(format!("{id}-close"));
        let mut pill = div()
            .id(id)
            .debug_selector(move || id.to_string())
            .relative()
            .h_full()
            .px(px(8.0))
            .flex()
            .items_center()
            .gap(px(5.0))
            .border_r_1()
            .border_color(border)
            .bg(if is_active {
                active_tab_bg
            } else {
                gpui_kit::transparent_black()
            })
            .text_xs()
            .font_weight(if is_active {
                FontWeight::SEMIBOLD
            } else {
                FontWeight::NORMAL
            })
            .text_color(if is_active { fg } else { muted })
            .whitespace_nowrap()
            .when(is_active && focused, |el| {
                el.child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .right_0()
                        .h(px(2.0))
                        .bg(accent),
                )
            });

        if let Some(on_sel) = tab.on_select {
            pill = pill
                .cursor_pointer()
                .hover(move |s| {
                    if is_active {
                        s.bg(active_tab_bg)
                    } else {
                        s.bg(hover).text_color(fg)
                    }
                })
                .on_click(cx.listener(move |this, _, _, cx| on_sel(this, cx)));
        }

        pill = pill.child(tab.label);

        if let Some(on_close) = tab.on_close {
            pill = pill.child(
                div()
                    .id(close_id)
                    .w(px(14.0))
                    .h(px(14.0))
                    .rounded(px(2.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .text_color(muted)
                    .hover(move |s| s.bg(hover).text_color(fg))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        on_close(this, cx);
                    }))
                    .child(Icon::new(IconName::X).size(px(10.0)).text_color(muted)),
            );
        }

        left_tabs = left_tabs.child(pill);
    }

    div()
        .h(px(26.0))
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(6.0))
        .bg(panel_bg)
        .border_b_1()
        .border_color(border)
        .child(left_tabs)
        .when_some(right_slot, |el, slot| {
            el.child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .h_full()
                    .pr(px(6.0))
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap(px(4.0))
                    .overflow_hidden()
                    .child(slot),
            )
        })
}
