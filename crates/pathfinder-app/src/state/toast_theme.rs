use crate::state::{ActiveModal, FocusedPane, PathFinderApp, ToastKind, ToastMessage, TopMenu};
use crate::theme_bridge::{
    apply_font_and_appearance_preferences, apply_theme_preference, apply_theme_with_system_hint,
};
use gpui_kit::{Context, Window};
use pathfinder_core::{Perspective, ThemePreference, UiFontFamily};

impl PathFinderApp {
    /// Returns `true` when `text` contains multiple lines or is wider than the
    /// available single-line bottom notification banner width.
    pub fn toast_exceeds_single_line(&self, text: &str) -> bool {
        let trimmed = text.trim_end_matches(['\r', '\n']);
        if trimmed.contains('\n') || trimmed.contains('\r') {
            return true;
        }
        let font_px = (self.settings.ui_font_size - 1.0).max(10.0);
        let est_width: f32 = trimmed
            .chars()
            .map(|ch| {
                if ch as u32 > 0x2E80 {
                    font_px
                } else {
                    font_px * 0.58
                }
            })
            .sum();
        let available = (self.last_viewport_width - 140.0).max(200.0);
        est_width > available
    }

    pub fn open_message_dialog(
        &mut self,
        kind: ToastKind,
        message: String,
        cx: &mut Context<Self>,
    ) {
        self.error_dialog_scroll_handle
            .set_offset(gpui_kit::point(gpui_kit::px(0.0), gpui_kit::px(0.0)));
        self.modal = ActiveModal::MessageDialog { kind, message };
        cx.notify();
    }

    pub fn notify_toast(
        &mut self,
        kind: ToastKind,
        text: impl Into<String>,
        cx: &mut Context<Self>,
    ) {
        let clean = text.into().trim_end_matches(['\r', '\n']).to_string();
        let overflows = self.toast_exceeds_single_line(&clean);
        self.toast = Some(ToastMessage {
            kind,
            text: clean.clone(),
        });
        if overflows
            && matches!(
                self.modal,
                ActiveModal::None | ActiveModal::MessageDialog { .. }
            )
        {
            self.error_dialog_scroll_handle
                .set_offset(gpui_kit::point(gpui_kit::px(0.0), gpui_kit::px(0.0)));
            self.modal = ActiveModal::MessageDialog {
                kind,
                message: clean,
            };
        }
        cx.notify();
    }

    pub fn clear_toast(&mut self, cx: &mut Context<Self>) {
        self.toast = None;
        cx.notify();
    }

    pub fn set_open_menu(&mut self, menu: Option<TopMenu>, cx: &mut Context<Self>) {
        if self.open_menu != menu {
            self.menu_scroll_offset = 0;
            self.open_submenu = None;
        }
        self.open_menu = menu;
        if menu.is_some() {
            self.open_toolbar_dropdown = None;
            self.files_view_menu_open = false;
            self.journal_view_menu_open = false;
            self.changes_menu_open = false;
            self.changes_lang_picker_open = false;
            self.context_menu = None;
            self.context_menu_scroll_offset = 0;
        }
        cx.notify();
    }

    pub fn set_open_toolbar_dropdown(
        &mut self,
        dd: Option<crate::state::ToolbarDropdown>,
        cx: &mut Context<Self>,
    ) {
        self.open_toolbar_dropdown = dd;
        if dd.is_some() {
            self.open_menu = None;
            self.open_submenu = None;
            self.files_view_menu_open = false;
            self.journal_view_menu_open = false;
            self.changes_menu_open = false;
            self.changes_lang_picker_open = false;
            self.context_menu = None;
            self.context_menu_scroll_offset = 0;
        }
        cx.notify();
    }

    pub fn set_changes_menu_open(&mut self, open: bool, cx: &mut Context<Self>) {
        self.changes_menu_open = open;
        if open {
            self.open_menu = None;
            self.open_submenu = None;
            self.open_toolbar_dropdown = None;
            self.files_view_menu_open = false;
            self.journal_view_menu_open = false;
            self.changes_lang_picker_open = false;
            self.context_menu = None;
            self.context_menu_scroll_offset = 0;
        }
        cx.notify();
    }

    pub fn set_theme_preference(
        &mut self,
        pref: ThemePreference,
        window: Option<&mut Window>,
        cx: &mut Context<Self>,
    ) {
        self.settings.theme = pref;
        self.palette = apply_theme_preference(pref, window, cx);
        let scale = self.settings.ui_scale_factor();
        apply_font_and_appearance_preferences(
            self.settings.ui_font_family,
            self.settings.ui_font_size * scale,
            self.settings.mono_font_size * scale,
            self.settings.scrollbar_always_visible,
            cx,
        );
        self.code_editor_input.update(cx, |s, cx| {
            let lang = s.language_name();
            if !lang.is_empty() {
                s.set_highlighter(lang, cx);
            }
        });
        self.persist_settings();
        cx.notify();
    }

    pub fn set_theme_preference_with_system_hint(
        &mut self,
        pref: ThemePreference,
        system_is_dark: bool,
        window: Option<&mut Window>,
        cx: &mut Context<Self>,
    ) {
        self.settings.theme = pref;
        self.palette = apply_theme_with_system_hint(pref, system_is_dark, window, cx);
        let scale = self.settings.ui_scale_factor();
        apply_font_and_appearance_preferences(
            self.settings.ui_font_family,
            self.settings.ui_font_size * scale,
            self.settings.mono_font_size * scale,
            self.settings.scrollbar_always_visible,
            cx,
        );
        self.code_editor_input.update(cx, |s, cx| {
            let lang = s.language_name();
            if !lang.is_empty() {
                s.set_highlighter(lang, cx);
            }
        });
        self.persist_settings();
        cx.notify();
    }

    /// Switches the bundled UI font family live and saves.
    pub fn set_ui_font_family(&mut self, family: UiFontFamily, cx: &mut Context<Self>) {
        self.settings.ui_font_family = family;
        self.apply_appearance_prefs(cx);
    }

    /// Sets UI zoom (`75%..=300%`, 5% steps), syncs the slider & window rem size live, and saves.
    pub fn set_ui_scale_percent(
        &mut self,
        percent: u16,
        window: Option<&mut Window>,
        cx: &mut Context<Self>,
    ) {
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

    pub fn set_perspective(&mut self, perspective: Perspective, cx: &mut Context<Self>) {
        self.perspective = perspective;
        self.focused_pane = match perspective {
            Perspective::WorkingTree | Perspective::Review => FocusedPane::Files,
            Perspective::Workflow => FocusedPane::WorkflowGraph,
            Perspective::LogGraph => FocusedPane::LogGraph,
        };
        self.settings.default_perspective = perspective;
        self.open_menu = None;
        self.menu_scroll_offset = 0;
        self.context_menu = None;
        self.context_menu_scroll_offset = 0;
        if let Some(tab) = self.active_tab_mut() {
            tab.release_inactive_perspective_data(perspective);
        }
        self.persist_settings();
        if self.active_tab().is_some() {
            match perspective {
                Perspective::WorkingTree | Perspective::Review => {
                    self.reload_active_diff_async(cx);
                    self.refresh_active_repo_with_recount(false, cx);
                }
                Perspective::LogGraph => {
                    self.load_log_page_async(0, cx);
                }
                Perspective::Workflow => {
                    self.reload_active_diff_async(cx);
                    self.load_log_page_async(0, cx);
                }
            }
        }
        cx.notify();
    }
}
