mod buttons;
mod left_primary;
mod left_secondary;
mod right;

use crate::state::{ActiveSpecialView, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use buttons::ToolbarColors;
use gpui_kit::{Context, IntoElement, ParentElement, Styled, Window, div, px};

/// Desktop icon-above-label toolbar directly beneath the menu bar with
/// grouped Git workflow buttons and right-aligned perspective switcher.
pub fn render_toolbar(
    app: &mut PathFinderApp,
    _window: &mut Window,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let p = app.palette.clone();
    let cat = app.catalog.clone();
    let colors = ToolbarColors::from_palette(&p);

    let has_repo = app.active_tab().is_some();
    let conflicts = app
        .active_tab()
        .map(|tab| tab.status.conflict_count())
        .unwrap_or(0);
    let active_view = app.active_tab().map(|tab| &tab.special_view);
    let index_editor_active = matches!(active_view, Some(ActiveSpecialView::IndexEditor { .. }));
    let blame_active = matches!(active_view, Some(ActiveSpecialView::Blame { .. }));
    let conflicts_active = matches!(active_view, Some(ActiveSpecialView::ConflictSolver(_)));

    let groups = app.settings.toolbar_groups.clone();
    let left = div()
        .flex()
        .items_center()
        .gap(px(1.0))
        .child(left_primary::render_primary_groups(
            &cat,
            &colors,
            &groups,
            has_repo,
            index_editor_active,
            cx,
        ))
        .child(left_secondary::render_secondary_groups(
            &cat,
            &colors,
            &groups,
            has_repo,
            conflicts,
            blame_active,
            conflicts_active,
            cx,
        ));

    let right_controls = right::render_right_controls(app, &p, &cat, &colors, cx);

    div()
        .min_h(gpui_kit::rems(2.875))
        .py(gpui_kit::rems(0.1875))
        .w_full()
        .flex()
        .items_center()
        .justify_between()
        .px(px(6.0))
        .bg(color_to_hsla(p.sidebar_bg))
        .border_b_1()
        .border_color(colors.border)
        .child(left)
        .child(right_controls)
}
