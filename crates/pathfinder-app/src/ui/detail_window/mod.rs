mod chrome;
mod host;
mod state;

pub(crate) use state::DetailWindowSlot;
pub(crate) use state::DetailWindowsState;

use super::chrome as ui_chrome;
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use chrome::{
    handle_detached_inspector_keydown, inspector_window_title, special_view_window_title,
};
use gpui_kit::component::input::InputEvent;
use gpui_kit::{
    Context, Entity, FocusHandle, InteractiveElement, IntoElement, KeyDownEvent, ParentElement,
    Render, Styled, Subscription, Window, div, prelude::FluentBuilder as _, px,
};
use state::render_detail_slot_content;

/// Native secondary OS window host rendering Commit/Stash Details or Special Views
/// while keeping the main Pathfinder workspace uncovered and interactive.
pub(crate) struct DetailWindowView {
    app: Entity<PathFinderApp>,
    slot: DetailWindowSlot,
    focus_handle: FocusHandle,
    last_title: String,
    _subs: Vec<Subscription>,
}

impl DetailWindowView {
    pub(crate) fn new(
        app: Entity<PathFinderApp>,
        slot: DetailWindowSlot,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let (scale, focus_handle, fc_line_input, ie_line_input) = app.read_with(cx, |a, _| {
            let fh = match slot {
                DetailWindowSlot::Inspector => a.modal_focus_handle.clone(),
                DetailWindowSlot::SpecialView => a.detail_windows.special_view_focus.clone(),
            };
            (
                a.settings.ui_scale_factor(),
                fh,
                a.file_compare_line_input.clone(),
                a.index_editor_line_input.clone(),
            )
        });
        window.set_rem_size(px(16.0 * scale));
        window.focus(&focus_handle, cx);

        let app_close = app.clone();
        window.on_window_should_close(cx, move |window, cx| {
            app_close.update(cx, |this, cx| {
                this.record_detail_window_bounds(slot, window, true);
                this.on_detached_window_closed(slot, cx);
            });
            // Close via GPUI's `remove_window()` instead of letting Win32 `DefWindowProcW`
            // destroy the HWND first; otherwise `WindowsWindow::drop` runs `RevokeDragDrop`
            // on a dead HWND and leaks `WindowsDragDropHandler(Rc<WindowsWindowInner>)`
            // along with the entire `DirectXRenderer` (~15-25 MB per closed window).
            window.remove_window();
            false
        });

        let mut subs = vec![
            cx.observe(&app, |_, _, cx| cx.notify()),
            cx.observe_window_bounds(window, move |view, window, cx| {
                view.app.update(cx, |this, _| {
                    this.record_detail_window_bounds(slot, window, false);
                });
            }),
        ];
        if slot == DetailWindowSlot::SpecialView {
            let app_enter = app.clone();
            subs.push(cx.subscribe_in(
                &fc_line_input,
                window,
                move |_, _, evt: &InputEvent, window, cx| {
                    if matches!(evt, InputEvent::PressEnter { .. }) {
                        app_enter.update(cx, |this, cx| {
                            if this.detail_windows.enabled {
                                this.on_file_compare_inline_enter(window, cx);
                            }
                        });
                    }
                },
            ));
            let app_ie_enter = app.clone();
            subs.push(cx.subscribe_in(
                &ie_line_input,
                window,
                move |_, _, evt: &InputEvent, window, cx| {
                    if matches!(evt, InputEvent::PressEnter { .. }) {
                        app_ie_enter.update(cx, |this, cx| {
                            if this.detail_windows.enabled {
                                this.on_index_editor_inline_enter(window, cx);
                            }
                        });
                    }
                },
            ));
        }

        Self {
            app,
            slot,
            focus_handle,
            last_title: String::new(),
            _subs: subs,
        }
    }
}

impl Render for DetailWindowView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (p, scale, title, still_open) = self.app.read_with(cx, |a, _| {
            let (t, open) = match self.slot {
                DetailWindowSlot::Inspector => (
                    inspector_window_title(a),
                    a.detail_windows.enabled && a.has_detached_inspector_modal(),
                ),
                DetailWindowSlot::SpecialView => (
                    special_view_window_title(a),
                    a.detail_windows.enabled && a.has_detached_special_view(),
                ),
            };
            (a.palette.clone(), a.settings.ui_scale_factor(), t, open)
        });

        let target_rem = px(16.0 * scale);
        if window.rem_size() != target_rem {
            window.set_rem_size(target_rem);
        }
        if title != self.last_title {
            window.set_window_title(&title);
            self.last_title = title.clone();
        }
        if !still_open {
            let slot = self.slot;
            self.app.update(cx, |this, _| {
                this.record_detail_window_bounds(slot, window, true);
            });
            window.defer(cx, |w, _| w.remove_window());
            return div()
                .size_full()
                .bg(color_to_hsla(p.editor_bg))
                .into_any_element();
        }

        let slot = self.slot;
        let app_for_keys = self.app.clone();
        let app_for_close = self.app.clone();
        let csd_titlebar = ui_chrome::render_csd_titlebar(
            title,
            &p,
            window,
            Some(Box::new(move |_, w, cx| {
                app_for_close.update(cx, |this, cx| {
                    this.record_detail_window_bounds(slot, w, true);
                    this.on_detached_window_closed(slot, cx);
                });
                w.remove_window();
            })),
        );
        let (content, ctx_overlay) = self.app.update(cx, |app, cx| {
            render_detail_slot_content(app, slot, &p, window, cx)
        });

        div()
            .id(match slot {
                DetailWindowSlot::Inspector => "detached-inspector-window",
                DetailWindowSlot::SpecialView => "detached-special-view-window",
            })
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .bg(color_to_hsla(p.editor_bg))
            .text_color(color_to_hsla(p.editor_fg))
            .track_focus(&self.focus_handle)
            .key_context(match slot {
                DetailWindowSlot::Inspector => "PathfinderModal",
                DetailWindowSlot::SpecialView => "PathfinderWorkspace",
            })
            .on_key_down(move |evt: &KeyDownEvent, window, cx| {
                if slot == DetailWindowSlot::Inspector
                    && handle_detached_inspector_keydown(&app_for_keys, evt, window, cx)
                {
                    cx.stop_propagation();
                }
            })
            .when_some(csd_titlebar, gpui_kit::ParentElement::child)
            .child(
                div()
                    .flex_1()
                    .min_h(px(0.0))
                    .w_full()
                    .overflow_hidden()
                    .child(content),
            )
            .when_some(ctx_overlay, gpui_kit::ParentElement::child)
            .into_any_element()
    }
}
