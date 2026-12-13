//! Starts the privacy-bounded startup telemetry task off the GPUI foreground
//! thread.

use crate::state::PathFinderApp;
use gpui_kit::Context;

impl PathFinderApp {
    /// Sends the one-shot anonymous startup event when telemetry is enabled.
    /// All filesystem and network work runs on the background executor.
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
