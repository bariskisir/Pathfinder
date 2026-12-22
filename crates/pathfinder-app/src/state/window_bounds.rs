use crate::state::PathFinderApp;
use crate::ui::DetailWindowSlot;
use crate::ui::chrome::build_os_window_options;
use gpui_kit::{
    AnyWindowHandle, App, AppContext, AsyncApp, Bounds, Context, Entity, Global, WeakEntity,
    Window, WindowBounds, point, px, size,
};
use pathfinder_core::{APP_NAME, APP_VERSION, WindowBoundsState};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

#[derive(Default)]
struct MainWindowRegistry {
    entries: Vec<(AnyWindowHandle, WeakEntity<PathFinderApp>)>,
}

impl Global for MainWindowRegistry {}

fn prune_dead_windows(entries: &mut Vec<(AnyWindowHandle, WeakEntity<PathFinderApp>)>, cx: &App) {
    let open = cx.windows();
    entries.retain(|(handle, weak)| weak.upgrade().is_some() && open.contains(handle));
}

pub(crate) fn register_main_window(
    handle: AnyWindowHandle,
    entity: WeakEntity<PathFinderApp>,
    cx: &mut App,
) {
    if !cx.has_global::<MainWindowRegistry>() {
        cx.set_global(MainWindowRegistry::default());
    }
    let open = cx.windows();
    let reg = cx.global_mut::<MainWindowRegistry>();
    reg.entries
        .retain(|(h, w)| w.upgrade().is_some() && open.contains(h));
    if !reg.entries.iter().any(|(h, _)| *h == handle) {
        reg.entries.push((handle, entity));
    }
}

pub(crate) fn unregister_main_window(handle: AnyWindowHandle, cx: &mut App) {
    if cx.has_global::<MainWindowRegistry>() {
        cx.global_mut::<MainWindowRegistry>()
            .entries
            .retain(|(h, _)| *h != handle);
    }
}

pub(crate) fn live_main_window_count(cx: &App) -> usize {
    if !cx.has_global::<MainWindowRegistry>() {
        return 1;
    }
    let open = cx.windows();
    let reg = cx.global::<MainWindowRegistry>();
    reg.entries
        .iter()
        .filter(|(h, w)| w.upgrade().is_some() && open.contains(h))
        .count()
}

/// Returns all currently live top-level Pathfinder windows and their root app entities.
pub fn registered_main_windows(cx: &App) -> Vec<(AnyWindowHandle, Entity<PathFinderApp>)> {
    if !cx.has_global::<MainWindowRegistry>() {
        return Vec::new();
    }
    let open = cx.windows();
    let reg = cx.global::<MainWindowRegistry>();
    reg.entries
        .iter()
        .filter_map(|(handle, weak)| {
            if !open.contains(handle) {
                return None;
            }
            weak.upgrade().map(|entity| (*handle, entity))
        })
        .collect()
}

fn find_window_for_repo(
    target: &Path,
    skip_handle: Option<AnyWindowHandle>,
    cx: &App,
) -> Option<AnyWindowHandle> {
    if !cx.has_global::<MainWindowRegistry>() {
        return None;
    }
    let open = cx.windows();
    let reg = cx.global::<MainWindowRegistry>();
    for (handle, weak) in &reg.entries {
        if Some(*handle) == skip_handle || !open.contains(handle) {
            continue;
        }
        if let Some(entity) = weak.upgrade()
            && entity
                .read(cx)
                .active_tab()
                .is_some_and(|t| t.repo.root() == target)
        {
            return Some(*handle);
        }
    }
    None
}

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

    /// Handles a window-close button click (`WM_CLOSE` or CSD titlebar close).
    /// When other Pathfinder main windows remain open, closes only this window cleanly
    /// via `window.remove_window()` without prompting for exit or quitting the process.
    pub fn handle_window_close_request(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let handle = window.window_handle();
        if live_main_window_count(cx) > 1 {
            self.record_window_bounds(window, true);
            self.close_all_detached_detail_windows(cx);
            unregister_main_window(handle, cx);
            window.remove_window();
            return false;
        }
        if self.confirmed_exit || !self.settings.confirm_before_exit {
            self.record_window_bounds(window, true);
            self.close_all_detached_detail_windows(cx);
            unregister_main_window(handle, cx);
            true
        } else {
            self.request_exit(window, cx);
            false
        }
    }

    /// Opens a fresh independent top-level Pathfinder window without disrupting existing tabs.
    pub fn open_new_window(&mut self, window: &Window, cx: &mut Context<Self>) {
        let cascaded =
            capture_bounds_state(window, self.settings.window_bounds).map(|b| WindowBoundsState {
                x: b.x + 32.0,
                y: b.y + 32.0,
                width: b.width,
                height: b.height,
                maximized: false,
            });
        let settings_clone = self.settings.clone();
        let settings_path_clone = self.settings_path.clone();
        let detached = self.detail_windows.enabled;

        cx.spawn(async move |_, cx: &mut AsyncApp| {
            cx.update(|cx| {
                #[allow(unused_mut)]
                let mut bounds = resolve_saved_window_bounds(cascaded, false, 1260.0, 780.0, cx);
                #[cfg(any(test, feature = "test-support"))]
                if let WindowBounds::Maximized(rect) = bounds {
                    bounds = WindowBounds::Windowed(rect);
                }
                let options = build_os_window_options(
                    format!("{APP_NAME} v{APP_VERSION}"),
                    bounds,
                    size(
                        px(WindowBoundsState::MIN_WIDTH),
                        px(WindowBoundsState::MIN_HEIGHT),
                    ),
                );
                if let Err(err) = gpui_kit::open_window(options, cx, move |new_window, cx| {
                    cx.new(|cx| {
                        let mut app = PathFinderApp::new(
                            settings_clone,
                            settings_path_clone,
                            None,
                            new_window,
                            cx,
                        );
                        app.set_detached_detail_windows(detached);
                        app
                    })
                }) {
                    tracing::error!(error = %err, "failed to open new Pathfinder window");
                }
            });
        })
        .detach();
    }

    /// Opens `path` in a separate top-level Pathfinder window so multiple projects can be
    /// worked on simultaneously in independent windows. Activates an existing window if
    /// `path` is already open in another Pathfinder window.
    pub fn open_repository_in_new_window(
        &mut self,
        path: PathBuf,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let caller_handle = window.window_handle();
        let cascaded =
            capture_bounds_state(window, self.settings.window_bounds).map(|b| WindowBoundsState {
                x: b.x + 32.0,
                y: b.y + 32.0,
                width: b.width,
                height: b.height,
                maximized: false,
            });
        let settings_clone = self.settings.clone();
        let settings_path_clone = self.settings_path.clone();
        let detached = self.detail_windows.enabled;

        // Run on the next foreground turn so the current entity update and Win32
        // click handler have completely unwound before inspecting other windows or
        // creating a new native OS window.
        cx.spawn(async move |_, cx: &mut AsyncApp| {
            cx.update(|cx| {
                let canonical = std::fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
                if let Some(existing) = find_window_for_repo(&canonical, Some(caller_handle), cx)
                    .or_else(|| find_window_for_repo(&path, Some(caller_handle), cx))
                {
                    let _ = existing.update(cx, |_, win, _| win.activate_window());
                    return;
                }

                if cx.has_global::<MainWindowRegistry>() {
                    let mut entries =
                        std::mem::take(&mut cx.global_mut::<MainWindowRegistry>().entries);
                    prune_dead_windows(&mut entries, cx);
                    cx.global_mut::<MainWindowRegistry>().entries = entries;
                }
                #[allow(unused_mut)]
                let mut bounds = resolve_saved_window_bounds(cascaded, false, 1260.0, 780.0, cx);
                #[cfg(any(test, feature = "test-support"))]
                if let WindowBounds::Maximized(rect) = bounds {
                    bounds = WindowBounds::Windowed(rect);
                }
                let options = build_os_window_options(
                    format!("{APP_NAME} v{APP_VERSION}"),
                    bounds,
                    size(
                        px(WindowBoundsState::MIN_WIDTH),
                        px(WindowBoundsState::MIN_HEIGHT),
                    ),
                );
                if let Err(err) = gpui_kit::open_window(options, cx, move |new_window, cx| {
                    cx.new(|cx| {
                        let mut app = PathFinderApp::new(
                            settings_clone,
                            settings_path_clone,
                            Some(path),
                            new_window,
                            cx,
                        );
                        app.set_detached_detail_windows(detached);
                        app
                    })
                }) {
                    tracing::error!(error = %err, "failed to open Pathfinder window for repository");
                }
            });
        })
        .detach();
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
