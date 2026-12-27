use crate::foundation::{
    AppSettings, ColorRgba, PathFinderPalette, ResolvedThemeMode, detect_system_dark_mode, resolve_theme_mode,
};
use gpui_kit::component::scroll::ScrollbarMode;
use gpui_kit::component::theme::{Theme, ThemeMode};
use gpui_kit::{App, Global, Hsla, Rgba, Window, WindowAppearance, px};
use std::sync::{Mutex, OnceLock};

static ACTIVE_MONO_FONT: OnceLock<Mutex<Option<gpui_kit::SharedString>>> = OnceLock::new();

#[derive(Debug, Clone)]
pub struct ActivePalette {
    pub palette: PathFinderPalette,
}

impl Global for ActivePalette {}

pub fn color_to_hsla(c: ColorRgba) -> Hsla {
    Hsla::from(Rgba { r: c.r as f32 / 255.0, g: c.g as f32 / 255.0, b: c.b as f32 / 255.0, a: c.a as f32 / 255.0 })
}

pub fn window_appearance_is_dark(appearance: WindowAppearance) -> bool {
    matches!(appearance, WindowAppearance::Dark | WindowAppearance::VibrantDark)
}

pub const CODE_FONT_SIZE_REMS: f32 = 0.78125;

pub fn system_mono_font_family() -> gpui_kit::SharedString {
    #[cfg(target_os = "windows")]
    {
        gpui_kit::SharedString::from("Consolas")
    }
    #[cfg(target_os = "macos")]
    {
        gpui_kit::SharedString::from("Menlo")
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        gpui_kit::SharedString::from("DejaVu Sans Mono")
    }
}

pub fn active_mono_font_family() -> gpui_kit::SharedString {
    if let Some(lock) = ACTIVE_MONO_FONT.get()
        && let Ok(guard) = lock.lock()
        && let Some(fam) = guard.as_ref()
    {
        return fam.clone();
    }
    gpui_kit::Font::default().family
}

fn sync_active_mono_font(cx: &App) {
    let resolved = Theme::global(cx).mono_font_family.clone();
    let lock = ACTIVE_MONO_FONT.get_or_init(|| Mutex::new(None));
    if let Ok(mut guard) = lock.lock() {
        *guard = Some(resolved);
    }
}

fn configure_metrics(theme: &mut Theme, settings: &AppSettings) {
    let scale = settings.ui_scale_factor();
    theme.font_family = gpui_kit::Font::default().family;
    theme.mono_font_family = system_mono_font_family();
    theme.font_size = px(13.0 * scale);
    theme.mono_font_size = px(12.5 * scale);
    theme.scrollbar_mode =
        if settings.scrollbar_always_visible { ScrollbarMode::Always } else { ScrollbarMode::Scrolling };
}

pub fn apply_appearance_preferences(settings: &AppSettings, cx: &mut App) {
    Theme::update(cx, |theme| configure_metrics(theme, settings));
    sync_active_mono_font(cx);
    cx.refresh_windows();
}

pub fn apply_theme(
    settings: &AppSettings,
    system_hint: Option<bool>,
    window: Option<&mut Window>,
    cx: &mut App,
) -> PathFinderPalette {
    let system_is_dark = system_hint
        .or_else(|| window.as_ref().map(|w| window_appearance_is_dark(w.appearance())))
        .unwrap_or_else(detect_system_dark_mode);
    let resolved = resolve_theme_mode(settings.theme, system_is_dark);
    let palette = PathFinderPalette::for_mode(resolved);
    let gpui_mode = match resolved {
        ResolvedThemeMode::Dark => ThemeMode::Dark,
        ResolvedThemeMode::Light => ThemeMode::Light,
    };

    Theme::change(gpui_mode, window, cx);

    Theme::update(cx, |theme| {
        configure_metrics(theme, settings);
        let style = &mut std::sync::Arc::make_mut(&mut theme.highlight_theme).style;
        style.editor_active_line = Some(if settings.editor_behavior.highlight_current_line {
            color_to_hsla(palette.list_hover_bg)
        } else {
            gpui_kit::transparent_black()
        });
        apply_colors(theme, &palette);
    });
    sync_active_mono_font(cx);
    cx.set_global(ActivePalette { palette: palette.clone() });
    cx.refresh_windows();
    palette
}

fn apply_colors(theme: &mut Theme, p: &PathFinderPalette) {
    theme.radius = px(f32::from(p.control_radius_px));
    theme.radius_lg = px(f32::from(p.panel_radius_px));
    let c = &mut theme.colors;
    c.background = color_to_hsla(p.editor_bg);
    c.foreground = color_to_hsla(p.editor_fg);
    c.border = color_to_hsla(p.border);
    c.ring = color_to_hsla(p.focus_border);
    c.input = color_to_hsla(p.input_border);
    c.caret = color_to_hsla(if p.mode.is_dark() { p.info_fg } else { p.accent_blue });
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
}
