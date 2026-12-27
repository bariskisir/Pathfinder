mod buttons;
mod dropdowns;
mod left_primary;
mod left_secondary;
mod right;

use crate::state::ActiveSpecialView;
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use buttons::ToolbarColors;
use gpui_kit::IntoElement;
use gpui_kit::ParentElement;
use gpui_kit::StatefulInteractiveElement;
use gpui_kit::Styled;
use gpui_kit::Window;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::div;
use gpui_kit::px;
use gpui_kit::rems;
use gpui_kit::{Context, InteractiveElement};
use left_primary::PrimaryToolbarState;
use left_secondary::SecondaryToolbarState;

pub fn render_toolbar(
    app: &mut PathFinderApp,
    window: &mut Window,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let p = app.palette.clone();
    let cat = app.catalog.clone();
    let colors = ToolbarColors::from_palette(&p);

    let has_repo = app.active_tab().is_some();
    let conflicts = app.active_tab().map(|tab| tab.status.conflict_count()).unwrap_or(0);
    let active_view = app.active_tab().map(|tab| &tab.special_view);
    let index_editor_active = matches!(active_view, Some(ActiveSpecialView::IndexEditor { .. }));
    let blame_active = matches!(active_view, Some(ActiveSpecialView::Blame { .. }));
    let conflicts_active = matches!(active_view, Some(ActiveSpecialView::ConflictSolver(_)));
    let perspective = app.perspective;

    let groups = app.settings.toolbar_groups.clone();
    let buttons = app.settings.toolbar_buttons.clone();
    let left = div()
        .id("toolbar-actions")
        .debug_selector(|| "toolbar-actions".to_string())
        .overflow_x_scroll()
        .track_scroll(&app.toolbar_scroll)
        .w_full()
        .min_w_0()
        .flex()
        .items_center()
        .gap(px(1.0))
        .child(left_primary::render_primary_groups(
            app,
            &p,
            &cat,
            &colors,
            &groups,
            &buttons,
            PrimaryToolbarState { has_repo, index_editor_active, perspective },
            cx,
        ))
        .child(left_secondary::render_secondary_groups(
            app,
            &p,
            &cat,
            &colors,
            &groups,
            &buttons,
            SecondaryToolbarState { has_repo, conflicts, blame_active, conflicts_active, perspective },
            cx,
        ));

    let compact = f32::from(window.viewport_size().width) < 620.0 * app.settings.ui_scale_factor();
    let right_controls = right::render_right_controls(app, &p, &cat, &colors, compact, cx);

    div()
        .flex_shrink_0()
        .min_h(rems(3.125))
        .py(rems(0.1875))
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .px(px(6.0))
        .bg(color_to_hsla(p.title_bar_bg))
        .border_b_1()
        .border_color(colors.border)
        .child(
            div()
                .relative()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .child(left)
                .horizontal_scrollbar(&app.toolbar_scroll),
        )
        .child(right_controls)
}
