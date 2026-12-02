#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use gpui_kit::{
    App, AppContext as _, Bounds, Menu, MenuItem, TitlebarOptions, WindowBounds, WindowOptions,
    point, px, size,
};
use pathfinder_app::actions::{
    CheckForUpdates, CloneRepo, OpenPreferences, OpenRepo, QuitApp, RefreshRepo, bind_shortcuts,
};
use pathfinder_app::state::PathFinderApp;
use pathfinder_core::{APP_NAME, APP_VERSION, AppSettings, WindowBoundsState};
use std::path::PathBuf;

fn install_native_menus(cx: &mut App) {
    cx.set_menus(vec![
        Menu {
            name: APP_NAME.into(),
            items: vec![
                MenuItem::action("Preferences...", OpenPreferences),
                MenuItem::action("Check for Updates...", CheckForUpdates),
                MenuItem::separator(),
                MenuItem::action(format!("Quit {APP_NAME}"), QuitApp),
            ],
            disabled: false,
        },
        Menu {
            name: "Repository".into(),
            items: vec![
                MenuItem::action("Open Repository...", OpenRepo),
                MenuItem::action("Clone Repository...", CloneRepo),
                MenuItem::action("Refresh", RefreshRepo),
            ],
            disabled: false,
        },
    ]);
}

fn resolve_startup_window_bounds(saved: Option<WindowBoundsState>, cx: &App) -> WindowBounds {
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
        WindowBounds::Windowed(Bounds::centered(None, size(px(1260.0), px(780.0)), cx))
    }
}

fn main() {
    // Clean up any `.old` executable left over from a previous cross-platform auto-update.
    pathfinder_updater::cleanup_old_binary();

    let initial_repo = std::env::args().nth(1).map(PathBuf::from);
    let settings_path = AppSettings::default_file_path();
    let settings = AppSettings::load_from_path(&settings_path);

    gpui_kit::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(move |cx: &mut App| {
            gpui_kit::init(cx);
            bind_shortcuts(cx);
            install_native_menus(cx);

            let window_bounds = resolve_startup_window_bounds(settings.window_bounds, cx);
            let options = WindowOptions {
                window_bounds: Some(window_bounds),
                window_min_size: Some(size(
                    px(WindowBoundsState::MIN_WIDTH),
                    px(WindowBoundsState::MIN_HEIGHT),
                )),
                titlebar: Some(TitlebarOptions {
                    title: Some(format!("{APP_NAME} v{APP_VERSION}").into()),
                    ..Default::default()
                }),
                ..Default::default()
            };

            let settings_clone = settings.clone();
            let settings_path_clone = settings_path.clone();
            let initial_repo_clone = initial_repo.clone();

            gpui_kit::open_window(options, cx, move |window, cx| {
                cx.new(|cx| {
                    PathFinderApp::new(
                        settings_clone,
                        settings_path_clone,
                        initial_repo_clone,
                        window,
                        cx,
                    )
                })
            })
            .expect("failed to open Pathfinder main window");
        });
}
