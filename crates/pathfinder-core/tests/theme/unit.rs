use pathfinder_core::{
    PathFinderPalette, ResolvedThemeMode, ThemePreference, UiFontFamily, resolve_theme_mode,
};
use pretty_assertions::assert_eq;

#[test]
fn default_theme_preference_uses_system() {
    assert_eq!(ThemePreference::default(), ThemePreference::System);
    assert_eq!(ThemePreference::ALL.len(), 3);
    assert_eq!(ThemePreference::Dark.label(), "Dark");
    assert_eq!(ThemePreference::Light.label(), "Light");
}

#[test]
fn theme_resolution_handles_all_modes() {
    assert_eq!(
        resolve_theme_mode(ThemePreference::System, true),
        ResolvedThemeMode::Dark
    );
    assert_eq!(
        resolve_theme_mode(ThemePreference::System, false),
        ResolvedThemeMode::Light
    );
    assert_eq!(
        resolve_theme_mode(ThemePreference::Dark, false),
        ResolvedThemeMode::Dark
    );
    assert_eq!(
        resolve_theme_mode(ThemePreference::Light, true),
        ResolvedThemeMode::Light
    );
}

#[test]
fn dark_palette_uses_neutral_charcoal_tokens_and_classic_radii() {
    let dark = PathFinderPalette::dark();
    assert_eq!(dark.mode, ResolvedThemeMode::Dark);
    assert_eq!(dark.name, "Dark");
    assert_eq!(dark.sidebar_bg.to_hex(), "#272727");
    assert_eq!(dark.editor_bg.to_hex(), "#222222");
    assert_eq!(dark.border.to_hex(), "#3A3A3A");
    assert_eq!(dark.accent_blue.to_hex(), "#156CCF");
    assert_eq!(dark.focus_border.to_hex(), "#1C83F2");
    assert_eq!(dark.list_active_selection_bg.to_hex(), "#484848");
    assert_eq!(dark.panel_radius_px, 0);
    assert_eq!(dark.control_radius_px, 2);
    assert_ne!(dark.list_active_selection_bg, dark.accent_blue);
}

#[test]
fn light_palette_uses_classic_tokens_and_radii() {
    let classic = PathFinderPalette::light();
    assert_eq!(classic.mode, ResolvedThemeMode::Light);
    assert_eq!(classic.name, "Light");
    assert_eq!(classic.title_bar_bg.to_hex(), "#ECECEC");
    assert_eq!(classic.editor_bg.to_hex(), "#FFFFFF");
    assert_eq!(classic.border.to_hex(), "#CACACA");
    assert_eq!(classic.accent_blue.to_hex(), "#146BD2");
    assert_eq!(classic.focus_border.to_hex(), "#1C7EEB");
    assert_eq!(classic.list_active_selection_bg.to_hex(), "#DEE4F3");
    assert_eq!(classic.panel_radius_px, 0);
    assert_eq!(classic.control_radius_px, 2);
}

#[test]
fn palettes_meet_wcag_aa_text_contrast() {
    for palette in [PathFinderPalette::dark(), PathFinderPalette::light()] {
        let editor_ratio = palette.editor_fg.contrast_ratio(palette.editor_bg);
        assert!(
            editor_ratio >= 7.0,
            "{} editor contrast too low: {:.2}",
            palette.name,
            editor_ratio
        );

        let accent_ratio = palette.accent_blue_fg.contrast_ratio(palette.accent_blue);
        assert!(
            accent_ratio >= 4.5,
            "{} accent button contrast too low: {:.2}",
            palette.name,
            accent_ratio
        );

        let selection_ratio = palette
            .list_active_selection_fg
            .contrast_ratio(palette.list_active_selection_bg);
        assert!(
            selection_ratio >= 4.5,
            "{} active selection contrast too low: {:.2}",
            palette.name,
            selection_ratio
        );
    }
}

#[test]
fn ui_font_family_resolution_is_non_empty() {
    for family in UiFontFamily::ALL {
        assert!(!family.label().is_empty());
        assert!(!family.resolved_gpui_family().is_empty());
    }
}

#[test]
fn theme_preference_json_roundtrip() {
    for pref in ThemePreference::ALL {
        let json = serde_json::to_string(&pref).unwrap();
        let round: ThemePreference = serde_json::from_str(&json).unwrap();
        assert_eq!(round, pref);
    }
}
