use crate::foundation::{Catalog, PathFinderPalette};
use crate::state::{FocusedPane, HoveredGutterBlock, PathFinderApp};
use crate::ui::views::diff_gutter::render_gutter_hover_hint;
use crate::ui::working_tree::{PaneTabSpec, render_pane_tab_header};
use gpui_kit::{Context, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder as _, px};

pub(super) fn render_changes_header_bar(
    header_title: String,
    focused: bool,
    hovered: Option<&HoveredGutterBlock>,
    ctrl_slot: gpui_kit::AnyElement,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let hover_hint = render_gutter_hover_hint(hovered, &["ch"], "ch-gutter-hover-hint", p, cat);

    let right_row = div()
        .flex()
        .items_center()
        .gap(px(6.0))
        .when_some(hover_hint, gpui_kit::ParentElement::child)
        .child(ctrl_slot)
        .into_any_element();

    render_pane_tab_header(
        vec![PaneTabSpec {
            id: "pane-tab-changes",
            label: header_title,
            active: true,
            on_select: Some(Box::new(|a, cx| {
                a.focused_pane = FocusedPane::Changes;
                cx.notify();
            })),
            on_close: Some(Box::new(|a, cx| {
                a.settings.pane_visibility.changes = false;
                a.persist_settings();
                cx.notify();
            })),
        }],
        focused,
        Some(right_row),
        p,
        cx,
    )
}
