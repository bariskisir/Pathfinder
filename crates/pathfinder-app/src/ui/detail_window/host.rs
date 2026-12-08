use super::super::chrome::build_os_window_options;
use super::DetailWindowView;
use super::chrome::{inspector_window_title, special_view_window_title};
use super::state::{DetailWindowSlot, inspector_slot_key, special_view_slot_key};
use crate::state::{ActiveModal, ActiveSpecialView, PathFinderApp, resolve_saved_window_bounds};
use gpui_kit::{AppContext as _, Context, Window, px, size};

impl PathFinderApp {
    pub(crate) fn has_detached_inspector_modal(&self) -> bool {
        matches!(
            self.modal,
            ActiveModal::CommitInspector { .. } | ActiveModal::StashInspector { .. }
        )
    }

    /// True when a modal dialog is actively blocking the main workspace window.
    pub(crate) fn has_blocking_main_modal(&self) -> bool {
        self.modal != ActiveModal::None
            && !(self.detail_windows.enabled && self.has_detached_inspector_modal())
    }

    pub(crate) fn has_detached_special_view(&self) -> bool {
        self.active_tab()
            .is_some_and(|t| !matches!(t.special_view, ActiveSpecialView::None))
    }

    pub(crate) fn is_special_view_window(&self, window: &Window) -> bool {
        self.detail_windows.special_view.handle == Some(window.window_handle())
    }

    pub(crate) fn focus_special_view_root(&self, window: &mut Window, cx: &mut Context<Self>) {
        let fh = if self.detail_windows.enabled {
            &self.detail_windows.special_view_focus
        } else {
            &self.focus_handle
        };
        window.focus(fh, cx);
    }

    pub fn set_detached_detail_windows(&mut self, enabled: bool) {
        self.detail_windows.enabled = enabled;
    }

    pub(crate) fn activate_main_window(&self, cx: &mut Context<Self>) {
        if let Some(h) = self.detail_windows.main_window {
            cx.defer(move |cx| {
                let _ = h.update(cx, |_, window, _| window.activate_window());
            });
        }
    }

    pub(crate) fn sync_detached_detail_windows(&mut self, cx: &mut Context<Self>) {
        if !self.detail_windows.enabled {
            return;
        }
        let (ik, sk) = (inspector_slot_key(self), special_view_slot_key(self));
        self.sync_detail_slot(DetailWindowSlot::Inspector, ik, cx);
        self.sync_detail_slot(DetailWindowSlot::SpecialView, sk, cx);
    }

    fn sync_detail_slot(
        &mut self,
        slot: DetailWindowSlot,
        want_key: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let want_focus = match slot {
            DetailWindowSlot::Inspector => std::mem::take(&mut self.detail_windows.focus_inspector),
            DetailWindowSlot::SpecialView => {
                std::mem::take(&mut self.detail_windows.focus_special_view)
            }
        };
        let slot_focus = match slot {
            DetailWindowSlot::Inspector => self.modal_focus_handle.clone(),
            DetailWindowSlot::SpecialView => self.detail_windows.special_view_focus.clone(),
        };
        let st = self.detail_windows.slot_mut(slot);
        let Some(key) = want_key else {
            if let Some(h) = st.handle.take() {
                st.last_key = None;
                let mh = (slot == DetailWindowSlot::Inspector && self.has_blocking_main_modal())
                    .then_some(self.detail_windows.main_window)
                    .flatten();
                cx.defer(move |cx| {
                    let _ = h.update(cx, |_, w, _| w.remove_window());
                    if let Some(m) = mh {
                        let _ = m.update(cx, |_, w, _| w.activate_window());
                    }
                });
            }
            return;
        };

        let key_changed = st.last_key.as_deref() != Some(key.as_str());
        st.last_key = Some(key);
        if let Some(h) = st.handle {
            if !(want_focus || key_changed)
                || h.update(cx, |_, w, cx| {
                    w.activate_window();
                    w.focus(&slot_focus, cx);
                })
                .is_ok()
            {
                return;
            }
            st.handle = None;
        }
        if st.opening {
            return;
        }
        st.opening = true;

        let (title, saved_bounds, w_px, h_px) = match slot {
            DetailWindowSlot::Inspector => (
                inspector_window_title(self),
                self.settings.inspector_window_bounds,
                1140.0,
                740.0,
            ),
            DetailWindowSlot::SpecialView => (
                special_view_window_title(self),
                self.settings.special_view_window_bounds,
                1220.0,
                780.0,
            ),
        };
        let app_entity = cx.entity();
        cx.defer(move |cx| {
            #[allow(unused_mut)]
            let mut bounds = resolve_saved_window_bounds(saved_bounds, true, w_px, h_px, cx);
            // GPUI's headless `TestWindow::zoom()` is `unimplemented!()`; downgrade only in tests.
            #[cfg(any(test, feature = "test-support"))]
            if let gpui_kit::WindowBounds::Maximized(rect) = bounds {
                bounds = gpui_kit::WindowBounds::Windowed(rect);
            }
            let options = build_os_window_options(title, bounds, size(px(720.0), px(480.0)));
            let app_for_win = app_entity.clone();
            let opened = gpui_kit::open_window(options, cx, move |window, cx| {
                cx.new(|cx| DetailWindowView::new(app_for_win, slot, window, cx))
            });
            app_entity.update(cx, |this, cx| {
                let st = this.detail_windows.slot_mut(slot);
                st.opening = false;
                if let Ok((handle, _)) = opened {
                    st.handle = Some(handle);
                }
                cx.notify();
            });
        });
    }

    pub(crate) fn close_inspector_modal(&mut self, cx: &mut Context<Self>) {
        if matches!(self.modal, ActiveModal::SshHostVerify(_)) {
            self.reject_ssh_host_verification(cx);
            return;
        }
        let was_commit = matches!(self.modal, ActiveModal::CommitInspector { .. });
        let was_stash = matches!(self.modal, ActiveModal::StashInspector { .. });
        self.modal = ActiveModal::None;
        self.release_closed_inspector_buffers(was_commit, was_stash);
        cx.notify();
    }

    /// Releases transient Commit/Stash Details buffers when the inspector closes and no
    /// inline pane in the active perspective needs them.
    pub(crate) fn release_closed_inspector_buffers(&mut self, was_commit: bool, was_stash: bool) {
        if was_commit
            && matches!(
                self.perspective,
                pathfinder_core::Perspective::WorkingTree | pathfinder_core::Perspective::Review
            )
            && self.return_commit_inspector.is_none()
        {
            self.commit_gen = self.commit_gen.wrapping_add(1);
            self.commit_file_gen = self.commit_file_gen.wrapping_add(1);
            if let Some(tab) = self.active_tab_mut() {
                tab.selected_commit_hash = None;
                tab.loading_commit_hash = None;
                tab.selected_commit_file_idx = 0;
                tab.selected_commit_sig = None;
                tab.selected_commit_note = None;
                tab.selected_commit_files = std::rc::Rc::new(Vec::new());
                tab.selected_commit_diffs = std::rc::Rc::new(Vec::new());
                tab.selected_commit_overview_ruler = std::rc::Rc::new(
                    crate::ui::views::overview_ruler::OverviewRulerModel::default(),
                );
            }
        }
        if was_stash
            && let Some(tab) = self.active_tab_mut()
            && tab.previewing_stash.is_none()
        {
            tab.selected_stash_diffs = std::rc::Rc::new(Vec::new());
        }
    }

    pub(crate) fn on_detached_window_closed(
        &mut self,
        slot: DetailWindowSlot,
        cx: &mut Context<Self>,
    ) {
        let st = self.detail_windows.slot_mut(slot);
        st.handle = None;
        st.last_key = None;
        match slot {
            DetailWindowSlot::Inspector => {
                if self.has_detached_inspector_modal() {
                    self.close_inspector_modal(cx);
                } else {
                    cx.notify();
                }
            }
            DetailWindowSlot::SpecialView => self.close_special_view(cx),
        }
    }

    pub(crate) fn close_all_detached_detail_windows(&mut self, cx: &mut Context<Self>) {
        let slots = [
            (
                DetailWindowSlot::Inspector,
                self.detail_windows.inspector.handle.take(),
            ),
            (
                DetailWindowSlot::SpecialView,
                self.detail_windows.special_view.handle.take(),
            ),
        ];
        for (slot, h) in slots {
            if let Some(handle) = h {
                let _ = handle.update(cx, |_, w, _| {
                    self.record_detail_window_bounds(slot, w, true);
                    w.remove_window();
                });
            }
        }
    }
}
