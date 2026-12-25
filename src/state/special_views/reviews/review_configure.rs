use crate::foundation::ReviewProviderConfig;
use crate::review::{ReviewCredentialStore, ReviewProviderKind, detect_review_target};
use crate::state::{ActiveModal, ActiveSpecialView, PathFinderApp, ToastKind};
use gpui_kit::{AsyncApp, Context, WeakEntity, Window};

impl PathFinderApp {
    pub fn refresh_review_auth_status_async(&self, cx: &mut Context<Self>) {
        let mut hosts = vec!["github.com".to_string()];
        for cfg in &self.settings.review_configs {
            if ReviewProviderKind::from_slug(&cfg.provider) == Some(ReviewProviderKind::GitHub)
                && !hosts.iter().any(|h| h.eq_ignore_ascii_case(&cfg.host))
            {
                hosts.push(cfg.host.clone());
            }
        }
        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let has_auth = cx
                .background_executor()
                .spawn(async move {
                    hosts
                        .into_iter()
                        .any(|h| ReviewCredentialStore::has_token(ReviewProviderKind::GitHub, &h).unwrap_or(false))
                })
                .await;
            let _ = this.update(cx, |app, cx| {
                if app.review_ui.has_any_auth != has_auth {
                    app.review_ui.has_any_auth = has_auth;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn open_review_configure_modal(
        &mut self,
        provider: ReviewProviderKind,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !provider.is_implemented() {
            let msg = self.tf("toast.review_not_implemented", &[("provider", provider.label())]);
            self.notify_toast(ToastKind::Info, msg, cx);
            return;
        }
        let inferred_host = self.active_tab().and_then(|tab| {
            tab.remotes
                .iter()
                .find(|r| r.name == "origin")
                .or_else(|| tab.remotes.first())
                .and_then(|r| detect_review_target(&r.name, &r.fetch_url, Some(provider), None).ok())
                .map(|t| t.host)
        });
        let configured = self
            .settings
            .review_configs
            .iter()
            .find(|c| ReviewProviderKind::from_slug(&c.provider) == Some(provider));
        let host = inferred_host
            .or_else(|| configured.map(|c| c.host.clone()))
            .unwrap_or_else(|| "github.com".to_string());
        let host_probe = host.clone();
        self.review_ui.oauth_gen = self.review_ui.oauth_gen.wrapping_add(1);
        self.open_modal(
            ActiveModal::ReviewConfigure {
                provider,
                host,
                has_saved_token: self.review_ui.has_any_auth,
                verify_status: None,
                oauth_starting: false,
                device_flow: None,
            },
            &[],
            window,
            cx,
        );

        if cfg!(any(test, feature = "test-support")) {
            return;
        }

        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let has_token = cx
                .background_executor()
                .spawn(async move { ReviewCredentialStore::has_token(provider, &host_probe).unwrap_or(false) })
                .await;
            let _ = this.update(cx, |app, cx| {
                app.review_ui.has_any_auth = has_token;
                if let ActiveModal::ReviewConfigure { has_saved_token, .. } = &mut app.modal {
                    *has_saved_token = has_token;
                    cx.notify();
                }
            });
        })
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
        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let res = cx
                .background_executor()
                .spawn(async move { ReviewCredentialStore::delete_token(provider, &host_clean) })
                .await;
            let _ = this.update(cx, |app, cx| match res {
                Ok(()) => {
                    app.review_ui.has_any_auth = false;
                    if let ActiveModal::ReviewConfigure { has_saved_token, verify_status, .. } = &mut app.modal {
                        *has_saved_token = false;
                        *verify_status = None;
                    }
                    app.notify_toast(ToastKind::Info, ok, cx);
                    if app
                        .active_tab()
                        .is_some_and(|t| matches!(t.special_view, ActiveSpecialView::ReviewBoard(_)))
                    {
                        app.sync_review_board(cx);
                    }
                    cx.notify();
                }
                Err(e) => app.notify_toast(ToastKind::Error, e.to_string(), cx),
            });
        })
        .detach();
    }

    pub(crate) fn upsert_review_host_config(
        &mut self,
        provider: ReviewProviderKind,
        host: String,
        api_base_url: Option<String>,
    ) {
        let slug = provider.slug().to_string();
        if let Some(existing) =
            self.settings.review_configs.iter_mut().find(|c| c.host.eq_ignore_ascii_case(&host))
        {
            existing.provider = slug;
            if api_base_url.is_some() {
                existing.api_base_url = api_base_url;
            }
        } else {
            self.settings.review_configs.push(ReviewProviderConfig {
                provider: slug,
                host,
                api_base_url,
                remote_name: None,
            });
        }
        self.persist_settings();
    }
}
