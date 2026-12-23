use crate::state::{ActiveModal, PathFinderApp};
use gpui_kit::{Context, Window};

impl PathFinderApp {
    pub fn open_modal(
        &mut self,
        modal: ActiveModal,
        values: &[&str],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.dismiss_popups();
        let inputs = [&self.modal_input_1, &self.modal_input_2, &self.modal_input_3];
        for (index, input) in inputs.into_iter().enumerate() {
            let value = values.get(index).copied().unwrap_or_default();
            input.update(cx, |s, cx| s.set_value(value, window, cx));
        }
        self.modal = modal;
        cx.notify();
    }
}
