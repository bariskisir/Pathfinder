use crate::state::{ActiveModal, PathFinderApp, ToastKind, ToastMessage};
use gpui_kit::Context;

impl PathFinderApp {
    pub fn toast_exceeds_single_line(&self, text: &str) -> bool {
        let trimmed = text.trim_end_matches(['\r', '\n']);
        if trimmed.contains('\n') || trimmed.contains('\r') {
            return true;
        }
        let font_px = 12.0 * self.settings.ui_scale_factor();
        let est_width: f32 =
            trimmed.chars().map(|ch| if ch as u32 > 0x2E80 { font_px } else { font_px * 0.58 }).sum();
        let available = (self.last_viewport_width - 140.0).max(200.0);
        est_width > available
    }

    pub fn open_message_dialog(&mut self, kind: ToastKind, message: String, cx: &mut Context<Self>) {
        self.error_dialog_scroll_handle.set_offset(gpui_kit::point(gpui_kit::px(0.0), gpui_kit::px(0.0)));
        self.modal = ActiveModal::MessageDialog { kind, message };
        cx.notify();
    }

    pub fn notify_toast(&mut self, kind: ToastKind, text: impl Into<String>, cx: &mut Context<Self>) {
        let clean = text.into().trim_end_matches(['\r', '\n']).to_string();
        let overflows = self.toast_exceeds_single_line(&clean);
        self.toast = Some(ToastMessage { kind, text: clean.clone() });
        if overflows && matches!(self.modal, ActiveModal::None | ActiveModal::MessageDialog { .. }) {
            self.open_message_dialog(kind, clean, cx);
        } else {
            cx.notify();
        }
    }

    pub fn clear_toast(&mut self, cx: &mut Context<Self>) {
        self.toast = None;
        cx.notify();
    }
}
