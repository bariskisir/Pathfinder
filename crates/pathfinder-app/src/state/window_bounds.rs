use crate::state::PathFinderApp;
use gpui_kit::{Context, Window, WindowBounds};
use pathfinder_core::{APP_NAME, APP_VERSION, WindowBoundsState};
use std::time::{Duration, Instant};

impl PathFinderApp {
    /// Captures and persists the live window coordinates, dimensions, and maximized state.
    pub fn record_window_bounds(&mut self, window: &Window, force: bool) {
        if !force
            && let Some(prev) = self.last_bounds_save
            && prev.elapsed() < Duration::from_millis(350)
        {
            return;
        }
        let wb = window.window_bounds();
        let (maximized, rect) = match wb {
            WindowBounds::Windowed(b) => (false, b),
            WindowBounds::Maximized(b) | WindowBounds::Fullscreen(b) => (true, b),
        };
        let w = f32::from(rect.size.width);
        let h = f32::from(rect.size.height);
        if w < 100.0 || h < 100.0 {
            return;
        }

        // When maximized, preserve the previous non-maximized rect if available so
        // un-maximizing on next launch still returns to the user's preferred windowed size.
        let next = if maximized {
            if let Some(prev) = self.settings.window_bounds {
                WindowBoundsState {
                    x: prev.x,
                    y: prev.y,
                    width: prev.width,
                    height: prev.height,
                    maximized: true,
                }
            } else {
                WindowBoundsState {
                    x: f32::from(rect.origin.x),
                    y: f32::from(rect.origin.y),
                    width: w,
                    height: h,
                    maximized: true,
                }
            }
        } else {
            WindowBoundsState {
                x: f32::from(rect.origin.x),
                y: f32::from(rect.origin.y),
                width: w,
                height: h,
                maximized: false,
            }
        };

        if self.settings.window_bounds != Some(next) || force {
            self.settings.window_bounds = Some(next);
            self.last_bounds_save = Some(Instant::now());
            self.persist_settings();
        }
    }

    pub fn quit_app(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.record_window_bounds(window, true);
        cx.quit();
    }

    /// Formats the native OS window title showing active project, branch, path,
    /// and Pathfinder version (`v0.2.0`). Stays invariant across perspectives
    /// and special views.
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
