use crate::foundation::{APP_NAME, APP_VERSION, AppSettings, WindowBoundsState};
use crate::state::{PathFinderApp, resolve_saved_window_bounds};
use crate::ui::chrome::build_os_window_options;
use gpui_kit::{App, AppContext, px, size};
use std::path::PathBuf;

pub(super) struct Startup {
    preferences: PathBuf,
    settings: AppSettings,
    repository: Option<PathBuf>,
}

impl Startup {
    pub fn load(repository: Option<PathBuf>) -> Self {
        let preferences = AppSettings::default_file_path();
        let settings = AppSettings::load_from_path(&preferences);
        Self { preferences, settings, repository }
    }

    pub fn open(self, cx: &mut App) -> anyhow::Result<()> {
        let bounds = resolve_saved_window_bounds(self.settings.window_bounds, false, 1260.0, 780.0, cx);
        let minimum = size(px(WindowBoundsState::MIN_WIDTH), px(WindowBoundsState::MIN_HEIGHT));
        let options = build_os_window_options(format!("{APP_NAME} v{APP_VERSION}"), bounds, minimum);
        gpui_kit::open_window(options, cx, move |window, cx| {
            cx.new(|cx| PathFinderApp::new(self.settings, self.preferences, self.repository, window, cx))
        })?;
        Ok(())
    }
}
