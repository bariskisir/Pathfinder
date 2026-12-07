use crate::state::PathFinderApp;
use crate::ui::DetailWindowSlot;
use gpui_kit::{App, Bounds, Context, Window, WindowBounds, point, px, size};
use pathfinder_core::{APP_NAME, APP_VERSION, WindowBoundsState};
use std::time::{Duration, Instant};

/// Resolves initial `WindowBounds` from persisted settings (clamped to connected displays),
/// or falls back to centered `default_w × default_h` (maximized when `default_maximized` is true).
pub fn resolve_saved_window_bounds(
    saved: Option<WindowBoundsState>,
    default_maximized: bool,
    default_w: f32,
    default_h: f32,
    cx: &App,
) -> WindowBounds {
    if let Some(wb) = saved {
        let displays: Vec<(f32, f32, f32, f32)> = cx
            .displays()
            .into_iter()
            .map(|d| {
                let b = d.bounds();
                (
                    f32::from(b.origin.x),
                    f32::from(b.origin.y),
                    f32::from(b.size.width),
                    f32::from(b.size.height),
                )
            })
            .collect();
        let clamped = wb.clamp_to_displays(&displays);
        let rect = Bounds {
            origin: point(px(clamped.x), px(clamped.y)),
            size: size(px(clamped.width), px(clamped.height)),
        };
        if clamped.maximized {
            WindowBounds::Maximized(rect)
        } else {
            WindowBounds::Windowed(rect)
        }
    } else {
        let rect = Bounds::centered(None, size(px(default_w), px(default_h)), cx);
        if default_maximized {
            WindowBounds::Maximized(rect)
        } else {
            WindowBounds::Windowed(rect)
        }
    }
}

fn capture_bounds_state(
    window: &Window,
    prev: Option<WindowBoundsState>,
) -> Option<WindowBoundsState> {
    let (maximized, rect) = match window.window_bounds() {
        WindowBounds::Windowed(b) => (false, b),
        WindowBounds::Maximized(b) | WindowBounds::Fullscreen(b) => (true, b),
    };
    let w = f32::from(rect.size.width);
    let h = f32::from(rect.size.height);
    if w < 100.0 || h < 100.0 {
        return None;
    }
    if maximized {
        if let Some(p) = prev {
            Some(WindowBoundsState {
                maximized: true,
                ..p
            })
        } else {
            Some(WindowBoundsState {
                x: f32::from(rect.origin.x),
                y: f32::from(rect.origin.y),
                width: w,
                height: h,
                maximized: true,
            })
        }
    } else {
        Some(WindowBoundsState {
            x: f32::from(rect.origin.x),
            y: f32::from(rect.origin.y),
            width: w,
            height: h,
            maximized: false,
        })
    }
}

impl PathFinderApp {
    /// Captures and persists the main window coordinates, dimensions, and maximized state.
    pub fn record_window_bounds(&mut self, window: &Window, force: bool) {
        if !force
            && let Some(prev) = self.last_bounds_save
            && prev.elapsed() < Duration::from_millis(350)
        {
            return;
        }
        let Some(next) = capture_bounds_state(window, self.settings.window_bounds) else {
            return;
        };
        if self.settings.window_bounds != Some(next) || force {
            self.settings.window_bounds = Some(next);
            self.last_bounds_save = Some(Instant::now());
            self.persist_settings();
        }
    }

    /// Captures and persists coordinates, size, and maximized state for a detached OS detail window.
    pub(crate) fn record_detail_window_bounds(
        &mut self,
        slot: DetailWindowSlot,
        window: &Window,
        force: bool,
    ) {
        if !force
            && let Some(prev) = self.last_bounds_save
            && prev.elapsed() < Duration::from_millis(350)
        {
            return;
        }
        let prev_saved = match slot {
            DetailWindowSlot::Inspector => self.settings.inspector_window_bounds,
            DetailWindowSlot::SpecialView => self.settings.special_view_window_bounds,
        };
        let Some(next) = capture_bounds_state(window, prev_saved) else {
            return;
        };
        if prev_saved != Some(next) || force {
            match slot {
                DetailWindowSlot::Inspector => self.settings.inspector_window_bounds = Some(next),
                DetailWindowSlot::SpecialView => {
                    self.settings.special_view_window_bounds = Some(next);
                }
            }
            self.last_bounds_save = Some(Instant::now());
            self.persist_settings();
        }
    }

    /// Requests application exit, prompting with `ActiveModal::ExitConfirm` when
    /// `AppSettings::confirm_before_exit` is enabled.
    pub fn request_exit(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.confirmed_exit || !self.settings.confirm_before_exit {
            self.confirm_and_quit_app(window, cx);
            return;
        }
        self.open_menu = None;
        self.open_toolbar_dropdown = None;
        self.context_menu = None;
        self.exit_confirm_dont_show = false;
        self.modal = crate::state::ActiveModal::ExitConfirm;
        self.activate_main_window(cx);
        cx.notify();
    }

    /// Finalizes application exit after confirmation (or when confirmation is disabled).
    pub fn confirm_and_quit_app(&mut self, window: &Window, cx: &mut Context<Self>) {
        if self.exit_confirm_dont_show && self.settings.confirm_before_exit {
            self.settings.confirm_before_exit = false;
            self.persist_settings();
        }
        self.confirmed_exit = true;
        self.modal = crate::state::ActiveModal::None;
        self.record_window_bounds(window, true);
        self.close_all_detached_detail_windows(cx);
        cx.quit();
    }

    pub fn quit_app(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.request_exit(window, cx);
    }

    /// Formats the native OS window title showing active project, branch, path,
    /// and Pathfinder version. Stays invariant across perspectives and special views.
    pub fn formatted_window_title(&self) -> String {
        let app_ver = format!("{APP_NAME} v{APP_VERSION}");
        let Some(tab) = self.active_tab() else {
            return app_ver;
        };
        let repo_name = tab.repo.repo_name();
        let branch = tab.status.branch.display_name();
        let repo_path = tab.repo.root().display();
        format!("{repo_name} [{branch}] ({repo_path}) - {app_ver}")
    }

    /// Synchronizes the native OS window title only when it actually changes.
    pub fn sync_window_title(&mut self, window: &mut Window) {
        let title = self.formatted_window_title();
        if title != self.last_window_title {
            self.last_window_title = title.clone();
            window.set_window_title(&title);
        }
    }
}
