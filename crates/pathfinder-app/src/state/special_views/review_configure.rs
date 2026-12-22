use crate::state::{ActiveModal, ActiveSpecialView, PathFinderApp, ToastKind};
use gpui_kit::{AsyncApp, Context, WeakEntity, Window};
use pathfinder_core::ReviewProviderConfig;
use pathfinder_review::{ReviewCredentialStore, ReviewProviderKind};

impl PathFinderApp {
    /// Opens the Review Provider configuration modal and checks whether a token is saved in the OS keychain.
    pub fn open_review_configure_modal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_menu = None;
        self.context_menu = None;

        let inferred = self.resolve_active_review_target().ok();
        let provider = inferred
            .as_ref()
            .map(|t| t.provider)
            .or_else(|| {
                self.settings
                    .review_configs
                    .first()
                    .and_then(|c| ReviewProviderKind::from_slug(&c.provider))
            })
            .unwrap_or(ReviewProviderKind::GitHub);
        let host = inferred
            .as_ref()
            .map(|t| t.host.clone())
            .or_else(|| self.settings.review_configs.first().map(|c| c.host.clone()))
            .unwrap_or_else(|| "github.com".to_string());
        let api_base = self
            .settings
            .review_configs
            .iter()
            .find(|c| c.host.eq_ignore_ascii_case(&host))
            .and_then(|c| c.api_base_url.clone())
            .unwrap_or_default();

        let host_probe = host.clone();
        self.open_modal_with_defaults(
            ActiveModal::ReviewConfigure {
                provider,
                host,
                has_saved_token: false,
            },
            ("Host", &host_probe),
            ("API Base URL", &api_base),
            ("Access Token", ""),
            window,
            cx,
        );

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let has_token = cx
                    .background_executor()
                    .spawn(async move {
                        ReviewCredentialStore::has_token(provider, &host_probe).unwrap_or(false)
                    })
                    .await;
                let _ = this.update(cx, |app, cx| {
                    if let ActiveModal::ReviewConfigure {
                        has_saved_token, ..
                    } = &mut app.modal
                    {
                        *has_saved_token = has_token;
                        cx.notify();
                    }
                });
            },
        )
        .detach();
    }

    pub fn save_review_configure_async(
        &mut self,
        provider: ReviewProviderKind,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let host = self
            .modal_input_1
            .read(cx)
            .value()
            .trim()
            .to_ascii_lowercase();
        let api_raw = self.modal_input_2.read(cx).value().trim().to_string();
        let token = self.modal_input_3.read(cx).value().trim().to_string();
        self.modal_input_3
            .update(cx, |s, cx| s.set_value(String::new(), window, cx));

        if host.is_empty() {
            let msg = self.t("toast.fields_required").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        }

        let api_opt = (!api_raw.is_empty()).then_some(api_raw);
        let slug = provider.slug().to_string();
        if let Some(existing) = self
            .settings
            .review_configs
            .iter_mut()
            .find(|c| c.host.eq_ignore_ascii_case(&host))
        {
            existing.provider = slug;
            existing.api_base_url = api_opt;
        } else {
            self.settings.review_configs.push(ReviewProviderConfig {
                provider: slug,
                host: host.clone(),
                api_base_url: api_opt,
                remote_name: None,
            });
        }
        self.persist_settings();
        self.modal = ActiveModal::None;
        cx.notify();

        if token.is_empty() {
            let msg = self.t("toast.review_config_saved").to_string();
            self.notify_toast(ToastKind::Success, msg, cx);
            return;
        }

        let ok = self.t("toast.review_config_saved").to_string();
        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let res = cx
                    .background_executor()
                    .spawn(
                        async move { ReviewCredentialStore::store_token(provider, &host, &token) },
                    )
                    .await;
                let _ = this.update(cx, |app, cx| match res {
                    Ok(()) => {
                        app.notify_toast(ToastKind::Success, ok, cx);
                        if app.active_tab().is_some_and(|t| {
                            matches!(t.special_view, ActiveSpecialView::ReviewBoard { .. })
                        }) {
                            app.sync_review_board(cx);
                        }
                    }
                    Err(e) => app.notify_toast(ToastKind::Error, e.to_string(), cx),
                });
            },
        )
        .detach();
    }

    pub fn delete_review_token_async(
        &mut self,
        provider: ReviewProviderKind,
        host: String,
        cx: &mut Context<Self>,
    ) {
        let host_clean = host.trim().to_ascii_lowercase();
        if host_clean.is_empty() {
            return;
        }
        let ok = self.t("toast.review_token_deleted").to_string();
        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let res = cx
                    .background_executor()
                    .spawn(
                        async move { ReviewCredentialStore::delete_token(provider, &host_clean) },
                    )
                    .await;
                let _ = this.update(cx, |app, cx| match res {
                    Ok(()) => {
                        if let ActiveModal::ReviewConfigure {
                            has_saved_token, ..
                        } = &mut app.modal
                        {
                            *has_saved_token = false;
                        }
                        app.notify_toast(ToastKind::Info, ok, cx);
                    }
                    Err(e) => app.notify_toast(ToastKind::Error, e.to_string(), cx),
                });
            },
        )
        .detach();
    }
}
