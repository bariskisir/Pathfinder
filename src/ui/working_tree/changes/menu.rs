use crate::foundation::{Catalog, DiffViewMode, PathFinderPalette, PlatformKind, current_platform};
use crate::git::DiffScope;
use crate::state::{PathFinderApp, PrefsTab};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::AppActionFn;
use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::Sizable;
use gpui_kit::component::input::Input;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::{
    Anchor, AnyElement, Context, InteractiveElement, IntoElement, MouseButton, MouseDownEvent, ParentElement,
    SharedString, StatefulInteractiveElement, Styled, anchored, deferred, div, prelude::FluentBuilder as _, px,
};

enum ChangesMenuEntry {
    Separator,
    Item {
        id: &'static str,
        label: String,
        shortcut: String,
        enabled: bool,
        marker: Option<&'static str>,
        action: AppActionFn,
    },
}

fn cmi(
    id: &'static str,
    label: String,
    shortcut: impl Into<String>,
    enabled: bool,
    marker: Option<&'static str>,
    action: AppActionFn,
) -> ChangesMenuEntry {
    ChangesMenuEntry::Item { id, label, shortcut: shortcut.into(), enabled, marker, action }
}

fn mod_prefix() -> &'static str {
    if current_platform() == PlatformKind::MacOs { "⌘" } else { "Ctrl+" }
}

pub(super) fn render_changes_menu_btn(
    app: &PathFinderApp,
    scope: &DiffScope,
    has_diff_lines: bool,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let muted = color_to_hsla(p.muted_fg);
    let hover = color_to_hsla(p.list_hover_bg);
    let accent = color_to_hsla(p.accent_blue);
    let is_open = app.changes_menu_open;
    let tip = cat.t("changes.menu_tooltip").to_string();

    let popup = is_open.then(|| render_changes_dropdown(app, scope, has_diff_lines, p, cat, cx));

    div()
        .relative()
        .flex_shrink_0()
        .child(
            div()
                .id("changes-menu-btn")
                .debug_selector(|| "changes-menu-btn".to_string())
                .w(px(22.0))
                .h(px(20.0))
                .rounded(px(3.0))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .bg(if is_open { hover } else { gpui_kit::transparent_black() })
                .hover(move |s| s.bg(hover))
                .tooltip(move |w, cx| Tooltip::new(tip.clone()).build(w, cx))
                .on_mouse_down(MouseButton::Left, |_, _, cx| {
                    cx.stop_propagation();
                })
                .on_click(cx.listener(|this, _, _, cx| {
                    let next = !this.changes_menu_open;
                    this.set_changes_menu_open(next, cx);
                }))
                .child(Icon::new(IconName::Menu).size(px(12.0)).text_color(if is_open { accent } else { muted })),
        )
        .when_some(popup, gpui_kit::ParentElement::child)
}

#[path = "inline_strip.rs"]
mod inline_strip;
#[path = "navigation_strip.rs"]
mod navigation_strip;
pub(super) use inline_strip::render_changes_inline_strip;
#[path = "dropdown.rs"]
mod dropdown;
use dropdown::render_changes_dropdown;
