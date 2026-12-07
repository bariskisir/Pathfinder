mod color;
mod dark;
mod light;
mod palette;

#[cfg(test)]
mod tests;

pub use color::ColorRgba;
pub use palette::PathFinderPalette;

use schemars::JsonSchema;
use serde::Deserialize;
use serde::Serialize;

/// User-selected theme mode persisted in settings. Defaults to `System`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum ThemePreference {
    #[default]
    System,
    Dark,
    Light,
}

impl ThemePreference {
    pub const ALL: [ThemePreference; 3] = [
        ThemePreference::System,
        ThemePreference::Dark,
        ThemePreference::Light,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ThemePreference::System => "System",
            ThemePreference::Dark => "Dark",
            ThemePreference::Light => "Light",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            ThemePreference::System => "System",
            ThemePreference::Dark => "Dark",
            ThemePreference::Light => "Light",
        }
    }
}

/// Concrete light/dark mode after evaluating OS preference.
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

/// Resolves a `ThemePreference` against the current OS dark mode state.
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

/// Queries the host OS dark/light preference using `dark-light`.
pub fn detect_system_dark_mode() -> bool {
    matches!(dark_light::detect(), Ok(dark_light::Mode::Dark))
}
