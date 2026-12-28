pub mod chrome;
mod detail_window;
pub mod dialogs;
pub mod format;
mod root_actions;
mod root_nav_actions;
pub mod views;
mod welcome;
pub mod widgets;
pub mod working_tree;

pub(crate) use detail_window::DetailWindowSlot;
pub(crate) use detail_window::DetailWindowsState;

use crate::foundation::Perspective;
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, MouseButton, MouseMoveEvent, MouseUpEvent, ParentElement, Render,
    Styled, Window, div, prelude::FluentBuilder as _,
};

impl Render for PathFinderApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.main_window_active = window.is_window_active();
        self.poll_watchers(cx);
        self.sync_window_title(window);
        self.sync_detached_detail_windows(cx);
        let target_rem = gpui_kit::px(16.0 * self.settings.ui_scale_factor());
        if window.rem_size() != target_rem {
            window.set_rem_size(target_rem);
        }

        let modal_open = self.has_blocking_main_modal();
        if modal_open && !self.last_modal_open {
            if !self.is_modal_input_focused(window, cx) {
                window.focus(&self.modal_focus_handle, cx);
            }
        } else if !modal_open && self.last_modal_open {
            window.focus(&self.focus_handle, cx);
        } else if modal_open
            && !self.modal_focus_handle.contains_focused(window, cx)
            && !self.is_modal_input_focused(window, cx)
        {
            window.focus(&self.modal_focus_handle, cx);
        }
        self.last_modal_open = modal_open;

        let p = self.palette.clone();
        let root_bg = color_to_hsla(p.editor_bg);
        let root_fg = color_to_hsla(p.editor_fg);

        let show_welcome = self.settings.show_welcome_dialog
            && self.active_tab().is_none()
            && self.settings.recent_repos.is_empty()
            && self.active_jobs == 0;
        let review_board_inline = !show_welcome
            && !self.detail_windows.enabled
            && self
                .active_tab()
                .is_some_and(|t| matches!(t.special_view, crate::state::ActiveSpecialView::ReviewBoard(_)));
        let menu_bar = chrome::render_menu_bar(self, window, cx);
        let toolbar = self.settings.show_toolbar.then(|| chrome::render_toolbar(self, window, cx));
        let action_banner = chrome::render_action_banner(self, window, cx);
        let bottom_notification =
            (!review_board_inline).then(|| chrome::render_bottom_notification_bar(self, window, cx)).flatten();
        let status_bar = chrome::render_status_bar(self, window, cx);
        let context_menu_overlay = if !self.detail_windows.enabled || window.is_window_active() {
            chrome::render_context_menu(self, window, cx)
        } else {
            None
        };
        let modal_overlay = dialogs::render_active_modal(self, window, cx);
        let main_workspace: gpui_kit::AnyElement = if show_welcome {
            welcome::render_welcome_screen(self, window, cx).into_any_element()
        } else if !self.detail_windows.enabled
            && let Some(special) = views::render_special_view(self, window, cx)
        {
            special
        } else if self.perspective != Perspective::Workflow
            && let Some(pane) = working_tree::render_maximized_pane(self, window, cx)
        {
            pane
        } else {
            match self.perspective {
                Perspective::WorkingTree => {
                    working_tree::render_working_tree_perspective(self, window, cx).into_any_element()
                }
                Perspective::Review => {
                    working_tree::render_review_perspective(self, window, cx).into_any_element()
                }
                Perspective::Workflow => views::render_workflow_perspective(self, window, cx).into_any_element(),
                Perspective::LogGraph | Perspective::Agents => {
                    views::render_log_graph_perspective(self, window, cx).into_any_element()
                }
            }
        };

        let is_col_resizing = self.active_col_resize.is_some();
        let root = div()
            .id("pathfinder-root")
            .debug_selector(|| "pathfinder-root".to_string())
            .key_context(if modal_open { "PathfinderModal" } else { "PathfinderWorkspace" })
            .track_focus(&self.focus_handle)
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .bg(root_bg)
            .text_color(root_fg)
            .when(is_col_resizing, gpui_kit::Styled::cursor_col_resize)
            .on_mouse_move(cx.listener(|this, evt: &MouseMoveEvent, _, cx| {
                if this.active_col_resize.is_some() {
                    if evt.dragging() {
                        this.update_column_resize(f32::from(evt.position.x), cx);
                    } else {
                        this.finish_column_resize(cx);
                    }
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _: &MouseUpEvent, _, cx| {
                    this.finish_column_resize(cx);
                }),
            );

        let root = root_actions::wire_workspace_actions(root, cx);
        let root = root_nav_actions::wire_navigation_actions(root, cx);
        let app_close = cx.entity();
        let csd_titlebar = chrome::render_csd_titlebar(
            self.formatted_window_title(),
            &p,
            window,
            Some(Box::new(move |_, w, cx| {
                app_close.update(cx, |this, cx| {
                    if this.handle_window_close_request(w, cx) {
                        w.remove_window();
                    }
                });
            })),
        );

        root.when_some(csd_titlebar, gpui_kit::ParentElement::child)
            .child(menu_bar)
            .when_some(toolbar, gpui_kit::ParentElement::child)
            .when_some(action_banner, gpui_kit::ParentElement::child)
            .child(
                div()
                    .id("workspace-host")
                    .debug_selector(|| "workspace-host".to_string())
                    .relative()
                    .flex_1()
                    .w_full()
                    .overflow_hidden()
                    .child(main_workspace)
                    .when_some(bottom_notification, gpui_kit::ParentElement::child),
            )
            .child(status_bar)
            .when_some(context_menu_overlay, gpui_kit::ParentElement::child)
            .when_some(modal_overlay, gpui_kit::ParentElement::child)
    }
}
