mod color;
mod dark;
mod light;
mod palette;

pub use color::ColorRgba;
pub use palette::PathFinderPalette;

use schemars::JsonSchema;
use serde::Deserialize;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default, JsonSchema)]
#[serde(rename_all = "lowercase")]
#[schemars(description = "User-selected theme mode persisted in settings. Defaults to `System`.")]
pub enum ThemePreference {
    #[default]
    System,
    Dark,
    Light,
}

impl ThemePreference {
    pub const ALL: [ThemePreference; 3] = [ThemePreference::System, ThemePreference::Dark, ThemePreference::Light];

    pub fn label(self) -> &'static str {
        match self {
            ThemePreference::System => "System",
            ThemePreference::Dark => "Dark",
            ThemePreference::Light => "Light",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ResolvedThemeMode {
    Dark,
    Light,
}

impl ResolvedThemeMode {
    pub fn is_dark(self) -> bool {
        matches!(self, ResolvedThemeMode::Dark)
    }
}

pub fn resolve_theme_mode(pref: ThemePreference, system_is_dark: bool) -> ResolvedThemeMode {
    match pref {
        ThemePreference::System => {
            if system_is_dark {
                ResolvedThemeMode::Dark
            } else {
                ResolvedThemeMode::Light
            }
        }
        ThemePreference::Dark => ResolvedThemeMode::Dark,
        ThemePreference::Light => ResolvedThemeMode::Light,
    }
}

pub fn detect_system_dark_mode() -> bool {
    matches!(dark_light::detect(), Ok(dark_light::Mode::Dark))
}
