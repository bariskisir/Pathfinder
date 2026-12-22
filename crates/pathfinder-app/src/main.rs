#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use gpui_kit::{App, AppContext as _, Menu, MenuItem, px, size};
use pathfinder_app::actions::{
    CheckForUpdates, CloneRepo, OpenPreferences, OpenRepo, QuitApp, RefreshRepo, bind_shortcuts,
};
use pathfinder_app::state::{PathFinderApp, resolve_saved_window_bounds};
use pathfinder_app::ui::chrome::build_os_window_options;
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

fn init_tracing() {
    use tracing_subscriber::EnvFilter;
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,pathfinder=info"));
    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(true)
        .try_init();
}

fn main() {
    init_tracing();
    // Clean up any `.old` executable left over from a previous cross-platform auto-update.
    pathfinder_updater::cleanup_old_binary();

    let initial_repo = std::env::args().nth(1).map(PathBuf::from);
    let settings_path = AppSettings::default_file_path();
    let settings = AppSettings::load_from_path(&settings_path);

    gpui_kit::application()
        .with_assets(pathfinder_app::assets::PathfinderAssets)
        .run(move |cx: &mut App| {
            gpui_kit::init(cx);
            pathfinder_app::assets::register_bundled_fonts(cx);
            bind_shortcuts(cx);
            install_native_menus(cx);

            let window_bounds =
                resolve_saved_window_bounds(settings.window_bounds, false, 1260.0, 780.0, cx);
            let options = build_os_window_options(
                format!("{APP_NAME} v{APP_VERSION}"),
                window_bounds,
                size(
                    px(WindowBoundsState::MIN_WIDTH),
                    px(WindowBoundsState::MIN_HEIGHT),
                ),
            );

            let settings_clone = settings.clone();
            let settings_path_clone = settings_path.clone();
            let initial_repo_clone = initial_repo;

            if let Err(err) = gpui_kit::open_window(options, cx, move |window, cx| {
                cx.new(|cx| {
                    let mut app = PathFinderApp::new(
                        settings_clone,
                        settings_path_clone,
                        initial_repo_clone,
                        window,
                        cx,
                    );
                    app.set_detached_detail_windows(true);
                    app
                })
            }) {
                tracing::error!(error = %err, "failed to open Pathfinder main window");
                cx.quit();
            }
        });
}
