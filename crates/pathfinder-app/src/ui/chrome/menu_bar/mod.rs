mod dropdown;
mod dropdown_scroll;
mod entries;
mod menu_branch;
mod menu_branch_commit;
mod menu_branch_gitflow;
mod menu_branch_rebase_bisect;
mod menu_edit;
mod menu_local;
mod menu_local_lfs;
mod menu_local_sub;
mod menu_query_tools;
mod menu_remote;
mod menu_remote_sub;
mod menu_repo;
mod menu_review;
mod menu_view;
mod menu_view_panes;
mod menu_window_help;
mod submenu;

use crate::state::{PathFinderApp, TopMenu};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::AppActionFn;
use dropdown::render_menu_dropdown;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, MouseButton, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder as _, px, rems,
};

pub(super) const MENU_ITEM_HEIGHT: f32 = 24.0;
pub(super) const MENU_SEP_HEIGHT: f32 = 7.0;
pub(super) const MENU_SCROLL_BTN_HEIGHT: f32 = 22.0;
pub(super) const MENU_CHROME_PADDING: f32 = 10.0;
pub(super) const MENU_SCROLL_STEP: usize = 3;

pub(super) enum MenuEntry {
    Item {
        id: String,
        label: String,
        shortcut: String,
        enabled: bool,
        action: AppActionFn,
    },
    Submenu {
        id: String,
        label: String,
        children: Vec<MenuEntry>,
    },
    Separator,
}

impl MenuEntry {
    pub(super) fn height(&self) -> f32 {
        match self {
            MenuEntry::Item { .. } | MenuEntry::Submenu { .. } => MENU_ITEM_HEIGHT,
            MenuEntry::Separator => MENU_SEP_HEIGHT,
        }
    }

    pub(super) fn is_separator(&self) -> bool {
        matches!(self, MenuEntry::Separator)
    }
}

pub(super) fn item(
    id: impl Into<String>,
    label: impl Into<String>,
    shortcut: impl Into<String>,
    action: AppActionFn,
) -> MenuEntry {
    item_if(id, label, shortcut, true, action)
}

pub(super) fn item_if(
    id: impl Into<String>,
    label: impl Into<String>,
    shortcut: impl Into<String>,
    enabled: bool,
    action: AppActionFn,
) -> MenuEntry {
    MenuEntry::Item {
        id: id.into(),
        label: label.into(),
        shortcut: shortcut.into(),
        enabled,
        action,
    }
}

pub(super) fn submenu(
    id: impl Into<String>,
    label: impl Into<String>,
    children: Vec<MenuEntry>,
) -> MenuEntry {
    MenuEntry::Submenu {
        id: id.into(),
        label: label.into(),
        children,
    }
}

pub(super) fn check(on: bool, text: String) -> String {
    if on {
        format!("✓ {text}")
    } else {
        format!("   {text}")
    }
}

/// Top desktop menu bar starting flush-left with `Repository` (window titlebar
/// already displays the application name). Dropdowns anchor directly beneath
/// their trigger button and automatically paginate with ▲ / ▼ scroll buttons
/// plus wheel scrolling when taller than the available viewport space.
pub fn render_menu_bar(
    app: &mut PathFinderApp,
    window: &mut Window,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let p = app.palette.clone();
    let title_bg = color_to_hsla(p.title_bar_bg);
    let title_fg = color_to_hsla(p.title_bar_fg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let hover_bg = color_to_hsla(p.list_hover_bg);
    let active_fg = color_to_hsla(p.accent_blue_fg);
    let open_menu = app.open_menu;
    let viewport_h = f32::from(window.viewport_size().height);

    let mut left = div().flex().items_center().gap(px(1.0));

    for menu in TopMenu::ALL {
        let is_open = open_menu == Some(menu);
        let label = app.t(menu.i18n_key()).to_string();
        let dropdown = if is_open {
            Some(render_menu_dropdown(app, menu, viewport_h, cx))
        } else {
            None
        };

        left = left.child(
            div()
                .id(SharedString::from(format!("menu-wrap-{menu:?}")))
                .relative()
                .child(
                    div()
                        .id(SharedString::from(format!("menu-{menu:?}")))
                        .debug_selector(move || format!("menu-btn-{menu:?}"))
                        .px(rems(0.4375))
                        .py(rems(0.1875))
                        .rounded(px(3.0))
                        .cursor_pointer()
                        .text_color(if is_open { active_fg } else { title_fg })
                        .bg(if is_open {
                            accent
                        } else {
                            gpui_kit::transparent_black()
                        })
                        .hover(move |s| {
                            if is_open {
                                s.bg(accent)
                            } else {
                                s.bg(hover_bg)
                            }
                        })
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                let next = if this.open_menu == Some(menu) {
                                    None
                                } else {
                                    Some(menu)
                                };
                                this.set_open_menu(next, cx);
                            }),
                        )
                        .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                            if *hovered && this.open_menu.is_some() && this.open_menu != Some(menu)
                            {
                                this.set_open_menu(Some(menu), cx);
                            }
                        }))
                        .child(label),
                )
                .when_some(dropdown, gpui_kit::ParentElement::child),
        );
    }

    div()
        .id("top-menu-bar")
        .debug_selector(|| "top-menu-bar".to_string())
        .min_h(gpui_kit::rems(1.75))
        .w_full()
        .flex()
        .items_center()
        .px(px(4.0))
        .bg(title_bg)
        .border_b_1()
        .border_color(border)
        .text_xs()
        .child(left)
}
