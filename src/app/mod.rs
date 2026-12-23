mod native_menu;
mod startup;
use gpui_kit::App;
use std::path::PathBuf;
use tracing_subscriber::EnvFilter;

pub fn run(repository: Option<PathBuf>) {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let _ = tracing_subscriber::fmt().with_env_filter(filter).with_target(true).try_init();
    crate::updates::cleanup_old_binary();
    let startup = startup::Startup::load(repository);
    gpui_kit::application().with_assets(crate::assets::PathfinderAssets).run(move |cx: &mut App| {
        gpui_kit::init(cx);
        crate::actions::bind_shortcuts(cx);
        native_menu::install(cx);
        if let Err(error) = startup.open(cx) {
            tracing::error!(%error, "Could not open the main window");
            cx.quit();
        }
    });
}
