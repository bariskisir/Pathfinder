use crate::state::PathFinderApp;
use gpui_kit::Context;

impl PathFinderApp {
    pub(crate) fn track_startup_telemetry(&self, cx: &mut Context<Self>) {
        let enabled = self.settings.telemetry_enabled;
        let locale = self.catalog.active_code().to_string();
        cx.spawn(async move |_, cx| {
            cx.background_executor()
                .spawn(async move {
                    if let Err(error) = crate::telemetry::track_startup(enabled, &locale) {
                        tracing::warn!(
                            error = %error,
                            "startup telemetry could not be sent"
                        );
                    }
                })
                .await;
        })
        .detach();
    }
}
