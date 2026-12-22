mod color;
mod dark;
mod light;
mod palette;

pub use color::ColorRgba;
pub use palette::PathFinderPalette;

use schemars::JsonSchema;
use serde::Deserialize;
use serde::Serialize;

/// UI typeface preference selectable in Appearance settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum UiFontFamily {
    /// Platform default UI font (`Inter` on Windows, `Source Sans 3` on Linux, system UI font on macOS).
    #[default]
    Default,
    Inter,
    SourceSans3,
    Roboto,
    IbmPlexSans,
    NotoSans,
}

impl UiFontFamily {
    pub const ALL: [Self; 6] = [
        Self::Default,
        Self::Inter,
        Self::SourceSans3,
        Self::Roboto,
        Self::IbmPlexSans,
        Self::NotoSans,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Default => "System",
            Self::Inter => "Inter",
            Self::SourceSans3 => "Source Sans 3",
            Self::Roboto => "Roboto",
            Self::IbmPlexSans => "IBM Plex Sans",
            Self::NotoSans => "Noto Sans",
        }
    }

    /// Returns the GPUI font family name registered at application startup.
    pub fn resolved_gpui_family(self) -> &'static str {
        match self {
            Self::Default => {
                if cfg!(target_os = "macos") {
                    ".SystemUIFont"
                } else if cfg!(target_os = "linux") {
                    "Source Sans 3"
                } else {
                    "Inter"
                }
            }
            Self::Inter => "Inter",
            Self::SourceSans3 => "Source Sans 3",
            Self::Roboto => "Roboto",
            Self::IbmPlexSans => "IBM Plex Sans",
            Self::NotoSans => "Noto Sans",
        }
    }
}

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
