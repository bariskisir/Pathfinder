use crate::foundation::{APP_NAME, APP_VERSION, WindowBoundsState};
use crate::state::PathFinderApp;
use crate::ui::DetailWindowSlot;
use crate::ui::chrome::build_os_window_options;
use gpui_kit::{
    AnyWindowHandle, App, AppContext, AsyncApp, Bounds, Context, Entity, Global, WeakEntity, Window, WindowBounds,
    point, px, size,
};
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

pub(crate) fn register_main_window(handle: AnyWindowHandle, entity: WeakEntity<PathFinderApp>, cx: &mut App) {
    if !cx.has_global::<MainWindowRegistry>() {
        cx.set_global(MainWindowRegistry::default());
    }
    let open = cx.windows();
    let reg = cx.global_mut::<MainWindowRegistry>();
    reg.entries.retain(|(h, w)| w.upgrade().is_some() && open.contains(h));
    if !reg.entries.iter().any(|(h, _)| *h == handle) {
        reg.entries.push((handle, entity));
    }
}

pub(crate) fn unregister_main_window(handle: AnyWindowHandle, cx: &mut App) {
    if cx.has_global::<MainWindowRegistry>() {
        cx.global_mut::<MainWindowRegistry>().entries.retain(|(h, _)| *h != handle);
    }
}

pub(crate) fn live_main_window_count(cx: &App) -> usize {
    if !cx.has_global::<MainWindowRegistry>() {
        return 1;
    }
    let open = cx.windows();
    let reg = cx.global::<MainWindowRegistry>();
    reg.entries.iter().filter(|(h, w)| w.upgrade().is_some() && open.contains(h)).count()
}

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
    perspective: Option<crate::foundation::Perspective>,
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
            && perspective.is_none_or(|p| entity.read(cx).perspective == p)
            && entity.read(cx).active_tab().is_some_and(|t| t.repo.root() == target)
        {
            return Some(*handle);
        }
    }
    None
}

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
                (f32::from(b.origin.x), f32::from(b.origin.y), f32::from(b.size.width), f32::from(b.size.height))
            })
            .collect();
        let clamped = wb.clamp_to_displays(&displays);
        let rect = Bounds {
            origin: point(px(clamped.x), px(clamped.y)),
            size: size(px(clamped.width), px(clamped.height)),
        };
        if clamped.maximized { WindowBounds::Maximized(rect) } else { WindowBounds::Windowed(rect) }
    } else {
        let rect = Bounds::centered(None, size(px(default_w), px(default_h)), cx);
        if default_maximized { WindowBounds::Maximized(rect) } else { WindowBounds::Windowed(rect) }
    }
}

fn capture_bounds_state(window: &Window, prev: Option<WindowBoundsState>) -> Option<WindowBoundsState> {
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
            Some(WindowBoundsState { maximized: true, ..p })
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

    pub(crate) fn record_detail_window_bounds(&mut self, slot: DetailWindowSlot, window: &Window, force: bool) {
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
}

#[path = "window_lifecycle.rs"]
mod window_lifecycle;
