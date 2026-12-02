use crate::state::{ActiveModal, PathFinderApp, PrefsTab};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{primary_btn, secondary_btn};
use gpui_kit::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::PathFinderPalette;

#[allow(clippy::too_many_arguments)]
pub fn render(
    app: &mut PathFinderApp,
    branch: String,
    remote: Option<String>,
    refspec: Option<String>,
    set_upstream: bool,
    push_tags: bool,
    details: String,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let bg = color_to_hsla(p.editor_bg);
    let err_bg = color_to_hsla(p.error_fg);
    let accent_fg = color_to_hsla(p.accent_blue_fg);
    let allowed = app.settings.allow_force_push;

    let headline = if allowed {
        cat.tf("push.force_confirm_headline", &[("branch", &branch)])
    } else {
        cat.tf("push.force_disabled_headline", &[("branch", &branch)])
    };
    let body_msg = if allowed {
        cat.t("push.force_confirm_body").to_string()
    } else {
        cat.t("push.force_disabled_body").to_string()
    };

    let mut details_col = div().w_full().flex_none().flex().flex_col().gap(px(2.0));
    for line in details.lines() {
        let text = if line.is_empty() {
            " ".to_string()
        } else {
            line.to_string()
        };
        details_col = details_col.child(div().w_full().min_w_0().child(text));
    }

    let footer = if allowed {
        div()
            .flex()
            .justify_end()
            .gap(px(8.0))
            .child(secondary_btn(
                "fp-cancel",
                cat.t("common.cancel").to_string(),
                p,
                cx,
                Box::new(|a, _, cx| {
                    a.modal = ActiveModal::None;
                    cx.notify();
                }),
            ))
            .child(
                div()
                    .id("fp-confirm")
                    .debug_selector(|| "fp-confirm".to_string())
                    .px(px(12.0))
                    .py(px(5.0))
                    .rounded(px(4.0))
                    .bg(err_bg)
                    .text_color(accent_fg)
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.execute_force_push_with_lease(
                            remote.clone(),
                            refspec.clone(),
                            set_upstream,
                            push_tags,
                            cx,
                        );
                    }))
                    .child(cat.t("push.force_confirm_btn").to_string()),
            )
    } else {
        div()
            .flex()
            .justify_end()
            .gap(px(8.0))
            .child(secondary_btn(
                "fp-open-prefs",
                cat.t("push.open_preferences").to_string(),
                p,
                cx,
                Box::new(|a, w, cx| {
                    a.open_preferences_modal(PrefsTab::Git, w, cx);
                }),
            ))
            .child(primary_btn(
                "fp-close",
                cat.t("error.ok").to_string(),
                p,
                cx,
                Box::new(|a, _, cx| {
                    a.modal = ActiveModal::None;
                    cx.notify();
                }),
            ))
    };

    (
        cat.t("push.force_confirm_title").to_string(),
        560.0,
        div()
            .id("force-push-dialog")
            .debug_selector(|| "force-push-dialog".to_string())
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(fg)
                    .child(headline),
            )
            .child(div().text_xs().text_color(muted).child(body_msg))
            .child(
                div()
                    .id("fp-details-box")
                    .max_h(px(130.0))
                    .overflow_y_scroll()
                    .p(px(8.0))
                    .rounded(px(4.0))
                    .bg(bg)
                    .border_1()
                    .border_color(border)
                    .font_family("Consolas")
                    .text_xs()
                    .text_color(fg)
                    .child(details_col),
            )
            .child(footer)
            .into_any_element(),
    )
}
