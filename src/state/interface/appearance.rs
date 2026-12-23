use crate::foundation::ThemePreference;
use crate::state::PathFinderApp;
use crate::theme_bridge::{apply_appearance_preferences, apply_theme};
use gpui_kit::{Context, Window};

impl PathFinderApp {
    pub fn set_theme_preference(
        &mut self,
        pref: ThemePreference,
        window: Option<&mut Window>,
        cx: &mut Context<Self>,
    ) {
        self.settings.theme = pref;
        self.refresh_theme(None, window, cx);
        self.persist_settings();
    }

    pub(crate) fn refresh_theme(
        &mut self,
        hint: Option<bool>,
        window: Option<&mut Window>,
        cx: &mut Context<Self>,
    ) {
        self.palette = apply_theme(&self.settings, hint, window, cx);
        self.code_editor_input.update(cx, |s, cx| {
            let lang = s.language_name();
            if !lang.is_empty() {
                s.set_highlighter(lang, cx);
            }
        });
        cx.notify();
    }

    pub fn apply_appearance_prefs(&mut self, cx: &mut Context<Self>) {
        apply_appearance_preferences(&self.settings, cx);
        self.persist_settings();
        cx.notify();
    }

    pub fn set_ui_scale_percent(&mut self, percent: u16, window: Option<&mut Window>, cx: &mut Context<Self>) {
        let clamped = percent.clamp(75, 300);
        let snapped = ((clamped + 2) / 5 * 5).clamp(75, 300);
        if self.settings.ui_scale_percent == snapped {
            return;
        }
        self.settings.ui_scale_percent = snapped;
        let factor = self.settings.ui_scale_factor();
        if let Some(w) = window {
            w.set_rem_size(gpui_kit::px(16.0 * factor));
            self.ui_scale_slider.update(cx, |s, cx| {
                if (s.value().start() - snapped as f32).abs() > 0.1 {
                    s.set_value(snapped as f32, w, cx);
                }
            });
        }
        self.apply_appearance_prefs(cx);
    }
}
