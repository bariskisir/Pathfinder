use crate::assets::PathfinderIcon;
use crate::review::{PullRequestState, ReviewProviderKind};
use crate::state::{PathFinderApp, ReviewBoardState};
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::{pill_btn, special_header, toggle_pill_btn};
use crate::ui::widgets::pf_icon;
use gpui_kit::component::resizable::{h_resizable, resizable_panel};
use gpui_kit::{Context, InteractiveElement, IntoElement, ParentElement, SharedString, Styled, Window, div, px};

mod commits_checks_tab;
mod conversation_tab;
mod create_form;
mod create_picker;
mod detail;
mod detail_actions;
mod files_comments;
mod files_diff;
mod files_tab;
mod pr_list;
mod pr_list_nav;

pub fn render_review_board_view(
    app: &mut PathFinderApp,
    state: ReviewBoardState,
    window: &mut Window,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let p = app.palette.clone();
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let bg = color_to_hsla(p.editor_bg);
    let side_bg = color_to_hsla(p.sidebar_bg);
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let widget_bg = color_to_hsla(p.widget_bg);

    let creating_pr = state.creating_pr;
    let actions = div()
        .flex()
        .items_center()
        .gap(px(6.0))
        .child(pill_btn(
            "rb-sync".into(),
            t("menu.review.sync"),
            widget_bg,
            fg,
            cx.listener(|this, _, _, cx| this.sync_review_board(cx)),
        ))
        .child(pill_btn(
            "rb-new-pr".into(),
            t("menu.review.create_pr"),
            widget_bg,
            fg,
            cx.listener(move |this, _, w, cx| this.toggle_review_create_mode(!creating_pr, w, cx)),
        ))
        .into_any_element();

    let mut target_strip = div().flex().items_center().flex_wrap().gap(px(8.0));
    if let Some(tgt) = &state.target {
        target_strip = target_strip.child(
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .text_xs()
                .text_color(fg)
                .child(pf_icon(PathfinderIcon::GitHub, 13.0, fg))
                .child(format!("{} · {}", tgt.host, tgt.project_path)),
        );
        if state.available_targets.len() > 1 {
            for avail in &state.available_targets {
                let rname = avail.remote_name.clone();
                let active = avail.remote_name == tgt.remote_name;
                target_strip = target_strip.child(toggle_pill_btn(
                    SharedString::from(format!("rb-remote-{}", avail.remote_name)),
                    avail.remote_name.clone(),
                    active,
                    &p,
                    cx.listener(move |this, _, _, cx| this.switch_review_remote(&rname, cx)),
                ));
            }
        }
    } else {
        target_strip = target_strip.child(div().text_xs().text_color(muted).child(t("review.no_remote")));
    }

    let mut state_pills = div().flex().items_center().gap(px(4.0));
    for st in PullRequestState::ALL {
        let id = SharedString::from(format!("rb-st-{}", st.label().to_ascii_lowercase()));
        state_pills = state_pills.child(toggle_pill_btn(
            id,
            t(st.i18n_key()),
            state.state_filter == st && !state.creating_pr,
            &p,
            cx.listener(move |this, _, _, cx| this.set_review_state_filter(st, cx)),
        ));
    }

    let sub_header = div()
        .px(px(10.0))
        .py(px(6.0))
        .bg(side_bg)
        .border_b_1()
        .border_color(border)
        .flex()
        .items_center()
        .justify_between()
        .flex_wrap()
        .gap(px(8.0))
        .child(target_strip)
        .child(state_pills);

    let body = if state.needs_token && !state.creating_pr {
        render_missing_token_state(&cat, &p, cx).into_any_element()
    } else {
        let left_panel = pr_list::render_pr_list(app, &state, cx).into_any_element();
        let right_panel = if state.creating_pr {
            create_form::render_create_pr_form(app, &state, cx).into_any_element()
        } else {
            detail::render_pr_detail(app, &state, cx).into_any_element()
        };
        div()
            .flex_1()
            .min_h(px(0.0))
            .w_full()
            .overflow_hidden()
            .child(
                h_resizable("rb-split")
                    .child(resizable_panel().size(px(330.0)).child(left_panel))
                    .child(resizable_panel().child(right_panel)),
            )
            .into_any_element()
    };

    let reserved_slot = crate::ui::chrome::render_reserved_bottom_notification_slot(app, window, cx);

    div()
        .id("review-board-view")
        .debug_selector(|| "review-board-view".to_string())
        .size_full()
        .flex()
        .flex_col()
        .bg(bg)
        .child(special_header(t("menu.review.pull_requests"), &p, actions))
        .child(sub_header)
        .child(body)
        .child(reserved_slot)
}

fn render_missing_token_state(
    cat: &crate::foundation::Catalog,
    p: &crate::foundation::PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let card_bg = color_to_hsla(p.sidebar_bg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);

    div()
        .id("rb-needs-token")
        .debug_selector(|| "rb-needs-token".to_string())
        .flex_1()
        .min_h(px(0.0))
        .w_full()
        .flex()
        .items_center()
        .justify_center()
        .p(px(24.0))
        .child(
            div()
                .w(px(460.0))
                .p(px(20.0))
                .rounded(px(6.0))
                .bg(card_bg)
                .border_1()
                .border_color(border)
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .text_sm()
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .text_color(fg)
                        .child(pf_icon(PathfinderIcon::GitHub, 16.0, fg))
                        .child(t("review.token_required_title")),
                )
                .child(div().text_xs().text_color(muted).child(t("review.token_missing_vault")))
                .child(div().flex().items_center().gap(px(8.0)).child(pill_btn(
                    "rb-onboard-configure".into(),
                    t("review.oauth_sign_in"),
                    accent,
                    accent_fg,
                    cx.listener(|this, _, w, cx| {
                        this.open_review_configure_modal(ReviewProviderKind::GitHub, w, cx);
                    }),
                ))),
        )
}
