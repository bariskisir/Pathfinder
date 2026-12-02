use super::*;

#[test]
fn default_theme_preference_is_system() {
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
fn dark_palette_uses_clean_slate_tokens() {
    let dark = PathFinderPalette::dark();
    assert_eq!(dark.mode, ResolvedThemeMode::Dark);
    assert_eq!(dark.name, "Dark");
    assert_eq!(dark.sidebar_bg.to_hex(), "#1B1C22");
    assert_eq!(dark.editor_bg.to_hex(), "#20222A");
    assert_eq!(dark.border.to_hex(), "#313440");
    assert_eq!(dark.accent_blue.to_hex(), "#2B67C9");
    assert_eq!(dark.list_active_selection_bg.to_hex(), "#26364D");
    assert_ne!(dark.list_active_selection_bg, dark.accent_blue);
}

#[test]
fn light_palette_uses_clean_neutral_tokens() {
    let light = PathFinderPalette::light();
    assert_eq!(light.mode, ResolvedThemeMode::Light);
    assert_eq!(light.name, "Light");
    assert_eq!(light.sidebar_bg.to_hex(), "#F5F4F2");
    assert_eq!(light.editor_bg.to_hex(), "#FFFFFF");
    assert_eq!(light.border.to_hex(), "#DAD8D5");
    assert_eq!(light.accent_blue.to_hex(), "#1E5EC4");
    assert_eq!(light.list_active_selection_bg.to_hex(), "#DCE9FB");
    assert_ne!(light.list_active_selection_bg, light.accent_blue);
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
fn theme_preference_json_roundtrip() {
    for pref in ThemePreference::ALL {
        let json = serde_json::to_string(&pref).unwrap();
        let decoded: ThemePreference = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded, pref);
    }
}
