use crate::assets::PathfinderIcon;
use crate::foundation::{PathFinderPalette, open_url};
use crate::review::ReviewProviderKind;
use crate::state::{ActiveModal, DeviceFlowModalState, PathFinderApp, ToastKind};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{pf_icon, primary_btn, secondary_btn};
use gpui_kit::{Context, InteractiveElement, IntoElement, ParentElement, Styled, div, px};

#[allow(clippy::too_many_arguments)]
pub(super) fn render_review_configure(
    app: &PathFinderApp,
    provider: ReviewProviderKind,
    host: String,
    has_saved_token: bool,
    verify_status: Option<(bool, String)>,
    oauth_starting: bool,
    device_flow: Option<DeviceFlowModalState>,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);
    let widget_bg = color_to_hsla(p.widget_bg);
    let sidebar_bg = color_to_hsla(p.sidebar_bg);
    let border = color_to_hsla(p.border);
    let ok_fg = color_to_hsla(p.git_added);
    let err_fg = color_to_hsla(p.error_fg);

    let provider_pills = div()
        .flex()
        .items_center()
        .flex_wrap()
        .gap(px(6.0))
        .child(
            div()
                .id("rev-cfg-gh")
                .debug_selector(|| "rev-cfg-gh".to_string())
                .px(px(10.0))
                .py(px(4.0))
                .rounded(px(4.0))
                .bg(accent)
                .text_color(accent_fg)
                .text_xs()
                .flex()
                .items_center()
                .gap(px(5.0))
                .child(pf_icon(PathfinderIcon::GitHub, 12.0, accent_fg))
                .child("GitHub"),
        )
        .child(disabled_provider_pill("rev-cfg-bb", PathfinderIcon::Bitbucket, "Bitbucket", &cat, p))
        .child(disabled_provider_pill("rev-cfg-gl", PathfinderIcon::GitLab, "GitLab", &cat, p));

    let mut oauth_box = div()
        .p(px(12.0))
        .rounded(px(5.0))
        .bg(sidebar_bg)
        .border_1()
        .border_color(border)
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .text_xs()
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .text_color(fg)
                        .child(pf_icon(PathfinderIcon::GitHub, 14.0, fg))
                        .child("GitHub OAuth"),
                )
                .child(div().text_xs().text_color(if has_saved_token { ok_fg } else { muted }).child(
                    if has_saved_token { t("review.oauth_connected") } else { t("review.oauth_not_connected") },
                )),
        );

    if oauth_starting {
        oauth_box = oauth_box.child(div().text_xs().text_color(muted).child(t("review.oauth_starting")));
    } else if let Some(df) = device_flow {
        let code_copy = df.user_code.clone();
        let url_open = df.verification_uri.clone();
        oauth_box = oauth_box
            .child(div().text_xs().text_color(muted).child(t("review.oauth_code_hint")))
            .child(
                div()
                    .flex()
                    .items_center()
                    .flex_wrap()
                    .gap(px(8.0))
                    .child(
                        div()
                            .id("rev-cfg-device-code")
                            .debug_selector(|| "rev-cfg-device-code".to_string())
                            .px(px(12.0))
                            .py(px(6.0))
                            .rounded(px(4.0))
                            .bg(widget_bg)
                            .border_1()
                            .border_color(accent)
                            .text_sm()
                            .font_weight(gpui_kit::FontWeight::BOLD)
                            .text_color(fg)
                            .child(df.user_code.clone()),
                    )
                    .child(secondary_btn(
                        "rev-cfg-copy-code",
                        t("review.oauth_copy_code"),
                        p,
                        cx,
                        Box::new(move |a, _, cx| {
                            cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(code_copy.clone()));
                            let msg = a.t("toast.review_code_copied").to_string();
                            a.notify_toast(ToastKind::Info, msg, cx);
                        }),
                    ))
                    .child(secondary_btn(
                        "rev-cfg-open-device",
                        t("review.oauth_open_browser"),
                        p,
                        cx,
                        Box::new(move |_, _, _| {
                            let _ = open_url(&url_open);
                        }),
                    ))
                    .child(secondary_btn(
                        "rev-cfg-oauth-cancel",
                        t("common.cancel"),
                        p,
                        cx,
                        Box::new(|a, _, cx| a.cancel_github_oauth(cx)),
                    )),
            )
            .child(div().text_xs().text_color(accent).child(df.status_message));
    } else if has_saved_token {
        let host_for_clear = host;
        oauth_box = oauth_box.child(div().flex().items_center().child(secondary_btn(
            "rev-cfg-clear",
            t("review.oauth_sign_out"),
            p,
            cx,
            Box::new(move |a, _, cx| {
                a.delete_review_token_async(provider, host_for_clear.clone(), cx);
            }),
        )));
    } else {
        oauth_box = oauth_box.child(div().flex().items_center().child(primary_btn(
            "rev-cfg-oauth-start",
            t("review.oauth_sign_in"),
            p,
            cx,
            Box::new(|a, _, cx| a.start_github_oauth_async(cx)),
        )));
    }

    let mut body = div().flex().flex_col().gap(px(10.0)).child(provider_pills).child(oauth_box);

    if let Some((ok, msg)) = verify_status {
        body = body.child(
            div()
                .px(px(8.0))
                .py(px(5.0))
                .rounded(px(4.0))
                .bg(sidebar_bg)
                .border_1()
                .border_color(if ok { ok_fg } else { err_fg })
                .text_xs()
                .text_color(if ok { ok_fg } else { err_fg })
                .child(msg),
        );
    }

    let footer = div().flex().justify_end().child(secondary_btn(
        "rev-cfg-cancel",
        t("common.close"),
        p,
        cx,
        Box::new(|a, _, cx| {
            a.review_ui.oauth_gen = a.review_ui.oauth_gen.wrapping_add(1);
            a.modal = ActiveModal::None;
            cx.notify();
        }),
    ));

    (t("dialog.review_configure_title"), 520.0, body.child(footer).into_any_element())
}

fn disabled_provider_pill(
    id: &'static str,
    icon: PathfinderIcon,
    provider_name: &'static str,
    cat: &crate::foundation::Catalog,
    p: &PathFinderPalette,
) -> impl IntoElement + use<> {
    let label = cat.tf("review.not_integrated_item", &[("provider", provider_name)]);
    let muted = color_to_hsla(p.muted_fg).opacity(0.6);
    div()
        .id(id)
        .debug_selector(move || id.to_string())
        .px(px(8.0))
        .py(px(4.0))
        .rounded(px(4.0))
        .bg(color_to_hsla(p.widget_bg).opacity(0.5))
        .text_color(muted)
        .text_xs()
        .flex()
        .items_center()
        .gap(px(5.0))
        .child(pf_icon(icon, 12.0, muted))
        .child(label)
}
