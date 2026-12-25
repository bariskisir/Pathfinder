use crate::foundation::open_url;
use crate::review::{
    DevicePollOutcome, ReviewClient, ReviewCredentialStore, ReviewProviderKind, default_api_base,
    poll_github_device_token, start_github_device_flow,
};
use crate::state::{ActiveModal, ActiveSpecialView, DeviceFlowModalState, PathFinderApp, ToastKind};
use gpui_kit::{AsyncApp, Context, WeakEntity};
use std::time::Duration;

impl PathFinderApp {
    pub fn cancel_github_oauth(&mut self, cx: &mut Context<Self>) {
        self.review_ui.oauth_gen = self.review_ui.oauth_gen.wrapping_add(1);
        if let ActiveModal::ReviewConfigure { oauth_starting, device_flow, .. } = &mut self.modal {
            *oauth_starting = false;
            *device_flow = None;
            cx.notify();
        }
    }

    pub fn start_github_oauth_async(&mut self, cx: &mut Context<Self>) {
        let host = match &self.modal {
            ActiveModal::ReviewConfigure { host, .. } if !host.trim().is_empty() => {
                host.trim().to_ascii_lowercase()
            }
            _ => "github.com".to_string(),
        };
        let api_base = self
            .settings
            .review_configs
            .iter()
            .find(|c| c.host.eq_ignore_ascii_case(&host))
            .and_then(|c| c.api_base_url.as_deref())
            .map(|s| s.trim_end_matches('/').to_string())
            .unwrap_or_else(|| default_api_base(ReviewProviderKind::GitHub, &host));

        self.review_ui.oauth_gen = self.review_ui.oauth_gen.wrapping_add(1);
        let oauth_gen = self.review_ui.oauth_gen;
        if let ActiveModal::ReviewConfigure { oauth_starting, device_flow, verify_status, .. } = &mut self.modal {
            *oauth_starting = true;
            *device_flow = None;
            *verify_status = None;
        }
        cx.notify();

        let host_for_req = host.clone();
        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let start_res =
                cx.background_executor().spawn(async move { start_github_device_flow(&host_for_req) }).await;

            let challenge = match start_res {
                Ok(ch) => ch,
                Err(e) => {
                    let _ = this.update(cx, |app, cx| {
                        if app.review_ui.oauth_gen != oauth_gen {
                            return;
                        }
                        if let ActiveModal::ReviewConfigure { oauth_starting, verify_status, .. } = &mut app.modal
                        {
                            *oauth_starting = false;
                            *verify_status = Some((false, e.to_string()));
                            cx.notify();
                        }
                    });
                    return;
                }
            };

            let user_code = challenge.user_code.clone();
            let verify_uri = challenge.verification_uri.clone();
            let _ = this.update(cx, |app, cx| {
                if app.review_ui.oauth_gen != oauth_gen {
                    return;
                }
                cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(user_code.clone()));
                let _ = open_url(&verify_uri);
                let waiting = app.t("review.oauth_waiting").to_string();
                if let ActiveModal::ReviewConfigure { oauth_starting, device_flow, .. } = &mut app.modal {
                    *oauth_starting = false;
                    *device_flow = Some(DeviceFlowModalState {
                        user_code: user_code.clone(),
                        verification_uri: verify_uri.clone(),
                        status_message: waiting,
                    });
                    cx.notify();
                }
            });

            let mut interval = challenge.interval.max(5);
            let max_polls = (challenge.expires_in / interval).clamp(12, 180);
            for _ in 0..max_polls {
                cx.background_executor().timer(Duration::from_secs(interval)).await;
                let still_active = this
                    .read_with(cx, |app, _| {
                        app.review_ui.oauth_gen == oauth_gen
                            && matches!(app.modal, ActiveModal::ReviewConfigure { .. })
                    })
                    .unwrap_or(false);
                if !still_active {
                    return;
                }
                let h = host.clone();
                let dc = challenge.device_code.clone();
                let poll = cx.background_executor().spawn(async move { poll_github_device_token(&h, &dc) }).await;

                match poll {
                    Ok(DevicePollOutcome::Pending) => {}
                    Ok(DevicePollOutcome::SlowDown(next_iv)) => {
                        interval = next_iv.max(interval.saturating_add(5));
                    }
                    Ok(DevicePollOutcome::Authorized(token)) => {
                        let h_save = host.clone();
                        let api = api_base.clone();
                        let verify = cx
                            .background_executor()
                            .spawn(async move {
                                ReviewCredentialStore::store_token(ReviewProviderKind::GitHub, &h_save, &token)?;
                                ReviewClient::verify_token(ReviewProviderKind::GitHub, &api, &token)
                            })
                            .await;
                        let _ = this.update(cx, |app, cx| {
                            if app.review_ui.oauth_gen != oauth_gen {
                                return;
                            }
                            let (ok_msg, verify_pair) = match verify {
                                Ok(user) => {
                                    let text = app.tf("review.verified_as", &[("login", &user.login)]);
                                    let toast = app.tf("toast.review_oauth_success", &[("login", &user.login)]);
                                    (Some(toast), (true, text))
                                }
                                Err(e) => (None, (false, e.to_string())),
                            };
                            app.upsert_review_host_config(ReviewProviderKind::GitHub, host.clone(), None);
                            app.review_ui.has_any_auth = verify_pair.0;
                            if let ActiveModal::ReviewConfigure {
                                has_saved_token,
                                verify_status,
                                oauth_starting,
                                device_flow,
                                ..
                            } = &mut app.modal
                            {
                                *oauth_starting = false;
                                *device_flow = None;
                                *has_saved_token = verify_pair.0;
                                *verify_status = Some(verify_pair);
                            }
                            if let Some(toast) = ok_msg {
                                app.notify_toast(ToastKind::Success, toast, cx);
                                if app
                                    .active_tab()
                                    .is_some_and(|t| matches!(t.special_view, ActiveSpecialView::ReviewBoard(_)))
                                {
                                    app.sync_review_board(cx);
                                }
                            }
                            cx.notify();
                        });
                        return;
                    }
                    Ok(DevicePollOutcome::Expired) => {
                        let _ = this.update(cx, |app, cx| {
                            let msg = app.t("review.oauth_expired").to_string();
                            if let ActiveModal::ReviewConfigure { device_flow, verify_status, .. } = &mut app.modal
                            {
                                *device_flow = None;
                                *verify_status = Some((false, msg));
                                cx.notify();
                            }
                        });
                        return;
                    }
                    Ok(DevicePollOutcome::Denied) => {
                        let _ = this.update(cx, |app, cx| {
                            let msg = app.t("review.oauth_denied").to_string();
                            if let ActiveModal::ReviewConfigure { device_flow, verify_status, .. } = &mut app.modal
                            {
                                *device_flow = None;
                                *verify_status = Some((false, msg));
                                cx.notify();
                            }
                        });
                        return;
                    }
                    Ok(DevicePollOutcome::Failed(err_msg)) => {
                        let _ = this.update(cx, |app, cx| {
                            if let ActiveModal::ReviewConfigure { device_flow, verify_status, .. } = &mut app.modal
                            {
                                *device_flow = None;
                                *verify_status = Some((false, err_msg));
                                cx.notify();
                            }
                        });
                        return;
                    }
                    Err(e) => {
                        let _ = this.update(cx, |app, cx| {
                            if let ActiveModal::ReviewConfigure { device_flow, verify_status, .. } = &mut app.modal
                            {
                                *device_flow = None;
                                *verify_status = Some((false, e.to_string()));
                                cx.notify();
                            }
                        });
                        return;
                    }
                }
            }
        })
        .detach();
    }
}
