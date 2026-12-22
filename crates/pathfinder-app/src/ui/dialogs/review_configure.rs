use crate::assets::PathfinderIcon;
use crate::state::{ActiveModal, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, pf_icon, primary_btn, secondary_btn};
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, prelude::FluentBuilder as _, px,
};
use pathfinder_core::PathFinderPalette;
use pathfinder_review::ReviewProviderKind;

/// Renders the `Review -> Configure...` modal for GitHub / GitLab endpoints and OS keychain PATs.
pub fn render_review_configure(
    app: &mut PathFinderApp,
    provider: ReviewProviderKind,
    host: String,
    has_saved_token: bool,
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
    let ok_fg = color_to_hsla(p.git_added);

    let provider_pills = div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .child(
            div()
                .id("rev-cfg-gh")
                .px(px(10.0))
                .py(px(4.0))
                .rounded(px(4.0))
                .cursor_pointer()
                .flex()
                .items_center()
                .gap(px(5.0))
                .text_xs()
                .bg(if provider == ReviewProviderKind::GitHub {
                    accent
                } else {
                    widget_bg
                })
                .text_color(if provider == ReviewProviderKind::GitHub {
                    accent_fg
                } else {
                    fg
                })
                .on_click(cx.listener(move |this, _, w, cx| {
                    this.modal_input_1
                        .update(cx, |s, cx| s.set_value("github.com", w, cx));
                    this.modal = ActiveModal::ReviewConfigure {
                        provider: ReviewProviderKind::GitHub,
                        host: "github.com".to_string(),
                        has_saved_token,
                    };
                    cx.notify();
                }))
                .child(pf_icon(
                    PathfinderIcon::GitHub,
                    12.0,
                    if provider == ReviewProviderKind::GitHub {
                        accent_fg
                    } else {
                        fg
                    },
                ))
                .child("GitHub"),
        )
        .child(
            div()
                .id("rev-cfg-gl")
                .px(px(10.0))
                .py(px(4.0))
                .rounded(px(4.0))
                .cursor_pointer()
                .flex()
                .items_center()
                .gap(px(5.0))
                .text_xs()
                .bg(if provider == ReviewProviderKind::GitLab {
                    accent
                } else {
                    widget_bg
                })
                .text_color(if provider == ReviewProviderKind::GitLab {
                    accent_fg
                } else {
                    fg
                })
                .on_click(cx.listener(move |this, _, w, cx| {
                    this.modal_input_1
                        .update(cx, |s, cx| s.set_value("gitlab.com", w, cx));
                    this.modal = ActiveModal::ReviewConfigure {
                        provider: ReviewProviderKind::GitLab,
                        host: "gitlab.com".to_string(),
                        has_saved_token,
                    };
                    cx.notify();
                }))
                .child(pf_icon(
                    PathfinderIcon::GitLab,
                    12.0,
                    if provider == ReviewProviderKind::GitLab {
                        accent_fg
                    } else {
                        fg
                    },
                ))
                .child("GitLab"),
        );

    (
        t("dialog.review_configure_title"),
        500.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(provider_pills)
            .child(modal_field(
                t("review.host_label"),
                &app.modal_input_1,
                muted,
            ))
            .child(modal_field(
                t("review.api_base_label"),
                &app.modal_input_2,
                muted,
            ))
            .child(modal_field(
                t("review.token_label"),
                &app.modal_input_3,
                muted,
            ))
            .child(
                div()
                    .text_xs()
                    .text_color(if has_saved_token { ok_fg } else { muted })
                    .child(if has_saved_token {
                        t("review.token_saved_vault")
                    } else {
                        t("review.token_missing_vault")
                    }),
            )
            .child(
                div()
                    .flex()
                    .justify_between()
                    .items_center()
                    .child(div().when(has_saved_token, |el| {
                        el.child(secondary_btn(
                            "rev-cfg-clear",
                            t("review.clear_token"),
                            p,
                            cx,
                            Box::new(move |a, _, cx| {
                                a.delete_review_token_async(provider, host.clone(), cx);
                            }),
                        ))
                    }))
                    .child(
                        div()
                            .flex()
                            .gap(px(8.0))
                            .child(secondary_btn(
                                "rev-cfg-cancel",
                                t("common.cancel"),
                                p,
                                cx,
                                Box::new(|a, w, cx| {
                                    a.modal_input_3
                                        .update(cx, |s, cx| s.set_value(String::new(), w, cx));
                                    a.modal = ActiveModal::None;
                                    cx.notify();
                                }),
                            ))
                            .child(primary_btn(
                                "rev-cfg-save",
                                t("common.save"),
                                p,
                                cx,
                                Box::new(move |a, w, cx| {
                                    a.save_review_configure_async(provider, w, cx);
                                }),
                            )),
                    ),
            )
            .into_any_element(),
    )
}
