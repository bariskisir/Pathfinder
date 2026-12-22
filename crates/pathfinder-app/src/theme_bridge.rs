use gpui_kit::component::scroll::ScrollbarMode;
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::{App, Global, Hsla, Rgba, Window, WindowAppearance, px};
use pathfinder_core::{
    ColorRgba, PathFinderPalette, ResolvedThemeMode, ThemePreference, UiFontFamily,
    detect_system_dark_mode, resolve_theme_mode,
};

/// Global active Pathfinder theme state (Dark / Light / System user preference).
#[derive(Debug, Clone)]
pub struct ActivePalette {
    pub palette: PathFinderPalette,
}

impl Global for ActivePalette {}

pub fn color_to_hsla(c: ColorRgba) -> Hsla {
    Hsla::from(Rgba {
        r: c.r as f32 / 255.0,
        g: c.g as f32 / 255.0,
        b: c.b as f32 / 255.0,
        a: c.a as f32 / 255.0,
    })
}

pub fn window_appearance_is_dark(appearance: WindowAppearance) -> bool {
    matches!(
        appearance,
        WindowAppearance::Dark | WindowAppearance::VibrantDark
    )
}

/// Applies Pathfinder font sizes and scrollbar visibility live to `gpui-component`'s `Theme`.
pub fn apply_appearance_preferences(
    ui_font_size: f32,
    mono_font_size: f32,
    scrollbar_always: bool,
    cx: &mut App,
) {
    apply_font_and_appearance_preferences(
        UiFontFamily::Default,
        ui_font_size,
        mono_font_size,
        scrollbar_always,
        cx,
    );
}

/// Applies bundled UI typeface, font sizes, and scrollbar visibility to `gpui-component`'s `Theme`.
pub fn apply_font_and_appearance_preferences(
    font_family: UiFontFamily,
    ui_font_size: f32,
    mono_font_size: f32,
    scrollbar_always: bool,
    cx: &mut App,
) {
    let ui_sz = ui_font_size.clamp(8.0, 64.0);
    let mono_sz = mono_font_size.clamp(8.0, 64.0);
    let family_name: gpui_kit::SharedString = font_family.resolved_gpui_family().into();
    let sb_mode = if scrollbar_always {
        ScrollbarMode::Always
    } else {
        ScrollbarMode::Scrolling
    };
    Theme::update(cx, move |theme| {
        theme.font_family = family_name;
        theme.font_size = px(ui_sz);
        theme.mono_font_size = px(mono_sz);
        theme.scrollbar_mode = sb_mode;
    });
    cx.refresh_windows();
}

/// Evaluates `ThemePreference` against the live window / OS appearance and applies
/// Pathfinder's Dark or Light color tokens to `gpui-component`'s `Theme`
/// and `ActivePalette` global.
pub fn apply_theme_preference(
    preference: ThemePreference,
    window: Option<&mut Window>,
    cx: &mut App,
) -> PathFinderPalette {
    let system_is_dark = match window.as_ref() {
        Some(w) => window_appearance_is_dark(w.appearance()),
        None => detect_system_dark_mode(),
    };
    apply_theme_with_system_hint(preference, system_is_dark, window, cx)
}

/// Deterministic variant used by both runtime appearance hooks and headless GPUI tests.
pub fn apply_theme_with_system_hint(
    preference: ThemePreference,
    system_is_dark: bool,
    window: Option<&mut Window>,
    cx: &mut App,
) -> PathFinderPalette {
    let resolved = resolve_theme_mode(preference, system_is_dark);
    let palette = PathFinderPalette::for_mode(resolved);
    let gpui_mode = match resolved {
        ResolvedThemeMode::Dark => ThemeMode::Dark,
        ResolvedThemeMode::Light => ThemeMode::Light,
    };

    // Step 1: Switch gpui-component's mode (loads matching syntax highlight & base appearance).
    Theme::change(gpui_mode, window, cx);

    // Step 2: Apply Pathfinder Dark / Light tokens cleanly via Theme::update.
    let p = palette.clone();
    Theme::update(cx, move |theme| {
        theme.radius = px(f32::from(p.control_radius_px));
        theme.radius_lg = px(f32::from(p.panel_radius_px));
        theme.font_size = px(13.0);
        theme.mono_font_size = px(12.5);
        theme.scrollbar_mode = ScrollbarMode::Always;

        let c = &mut theme.colors;
        c.background = color_to_hsla(p.editor_bg);
        c.foreground = color_to_hsla(p.editor_fg);
        c.border = color_to_hsla(p.border);
        c.ring = color_to_hsla(p.focus_border);
        c.input = color_to_hsla(p.input_border);
        c.caret = color_to_hsla(if p.mode.is_dark() {
            p.info_fg
        } else {
            p.accent_blue
        });
        c.selection = color_to_hsla(p.editor_selection_bg);

        c.title_bar = color_to_hsla(p.title_bar_bg);
        c.title_bar_border = color_to_hsla(p.border);
        c.window_border = color_to_hsla(p.border);
        c.status_bar = color_to_hsla(p.status_bar_bg);
        c.status_bar_border = color_to_hsla(p.status_bar_border);

        c.sidebar = color_to_hsla(p.sidebar_bg);
        c.sidebar_foreground = color_to_hsla(p.sidebar_fg);
        c.sidebar_border = color_to_hsla(p.border);
        c.sidebar_accent = color_to_hsla(p.list_active_selection_bg);
        c.sidebar_accent_foreground = color_to_hsla(p.list_active_selection_fg);
        c.sidebar_primary = color_to_hsla(p.accent_blue);
        c.sidebar_primary_foreground = color_to_hsla(p.accent_blue_fg);

        c.primary = color_to_hsla(p.accent_blue);
        c.primary_hover = color_to_hsla(p.accent_blue_hover);
        c.primary_active = color_to_hsla(p.accent_blue_hover);
        c.primary_foreground = color_to_hsla(p.accent_blue_fg);

        c.button_primary = color_to_hsla(p.accent_blue);
        c.button_primary_hover = color_to_hsla(p.accent_blue_hover);
        c.button_primary_active = color_to_hsla(p.accent_blue_hover);
        c.button_primary_foreground = color_to_hsla(p.accent_blue_fg);

        c.secondary = color_to_hsla(p.widget_bg);
        c.secondary_hover = color_to_hsla(p.list_hover_bg);
        c.secondary_active = color_to_hsla(p.list_inactive_selection_bg);
        c.secondary_foreground = color_to_hsla(p.editor_fg);

        c.accent = color_to_hsla(p.list_hover_bg);
        c.accent_foreground = color_to_hsla(p.tab_active_fg);
        c.muted = color_to_hsla(p.panel_bg);
        c.muted_foreground = color_to_hsla(p.muted_fg);

        c.popover = color_to_hsla(p.menu_bg);
        c.popover_foreground = color_to_hsla(p.editor_fg);

        c.list = color_to_hsla(p.editor_bg);
        c.list_active = color_to_hsla(p.list_active_selection_bg);
        c.list_active_border = color_to_hsla(p.focus_border);
        c.list_hover = color_to_hsla(p.list_hover_bg);
        c.list_head = color_to_hsla(p.panel_bg);
        c.list_even = color_to_hsla(p.editor_bg);
        c.list_highlight_foreground = color_to_hsla(p.accent_blue);

        c.table = color_to_hsla(p.editor_bg);
        c.table_active = color_to_hsla(p.list_active_selection_bg);
        c.table_active_border = color_to_hsla(p.focus_border);
        c.table_hover = color_to_hsla(p.list_hover_bg);
        c.table_head = color_to_hsla(p.panel_bg);
        c.table_head_foreground = color_to_hsla(p.muted_fg);
        c.table_even = color_to_hsla(p.editor_bg);
        c.table_row_border = color_to_hsla(p.border);

        c.tab_bar = color_to_hsla(p.tab_inactive_bg);
        c.tab = color_to_hsla(p.tab_inactive_bg);
        c.tab_foreground = color_to_hsla(p.tab_inactive_fg);
        c.tab_active = color_to_hsla(p.tab_active_bg);
        c.tab_active_foreground = color_to_hsla(p.tab_active_fg);

        c.link = color_to_hsla(p.link_fg);
        c.link_hover = color_to_hsla(p.link_fg);
        c.link_active = color_to_hsla(p.link_fg);

        c.danger = color_to_hsla(p.error_fg);
        c.danger_foreground = color_to_hsla(p.accent_blue_fg);
        c.warning = color_to_hsla(p.warning_fg);
        c.info = color_to_hsla(p.info_fg);
        c.success = color_to_hsla(p.gutter_added);
        c.progress_bar = color_to_hsla(p.accent_blue);
        c.drag_border = color_to_hsla(p.accent_blue);
    });

    cx.set_global(ActivePalette {
        palette: palette.clone(),
    });
    cx.refresh_windows();
    palette
}
