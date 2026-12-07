use super::controls::{pref_chk_row, pref_pill};
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use gpui_kit::{Context, IntoElement, ParentElement, Styled, div, px};
use pathfinder_core::{DefaultPullMode, PathFinderPalette};

pub(super) fn render_pull_push_defaults(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);

    let auto_ref = app.settings.auto_refresh_enabled;
    let pull_mode = app.settings.default_pull_mode;
    let pull_auto = app.settings.pull_autostash;
    let fetch_prune = app.settings.fetch_prune;
    let fetch_tags = app.settings.fetch_tags;
    let confirm_before_push = app.settings.confirm_before_push;
    let allow_force_push = app.settings.allow_force_push;
    let subj_limit = app.settings.commit_subject_limit;

    let mut subj_row = div().flex().items_center().gap(px(6.0)).child(
        div()
            .text_color(muted)
            .child(t("prefs.commit_subject_limit")),
    );
    for lim in [50usize, 72, 80, 100] {
        subj_row = subj_row.child(pref_pill(
            format!("pr-clim-{lim}"),
            format!("{lim}"),
            subj_limit == lim,
            p,
            cx,
            Box::new(move |a, _, cx| {
                a.settings.commit_subject_limit = lim;
                a.persist_settings();
                cx.notify();
            }),
        ));
    }

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .child(t("prefs.pull_fetch_heading")),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .child(div().text_color(muted).child(t("prefs.default_pull_mode")))
                .child(pref_pill(
                    "pr-pm-merge",
                    t("toolbar.merge"),
                    pull_mode == DefaultPullMode::Merge,
                    p,
                    cx,
                    Box::new(|a, _, cx| {
                        a.settings.default_pull_mode = DefaultPullMode::Merge;
                        a.persist_settings();
                        cx.notify();
                    }),
                ))
                .child(pref_pill(
                    "pr-pm-rebase",
                    t("toolbar.rebase"),
                    pull_mode == DefaultPullMode::Rebase,
                    p,
                    cx,
                    Box::new(|a, _, cx| {
                        a.settings.default_pull_mode = DefaultPullMode::Rebase;
                        a.persist_settings();
                        cx.notify();
                    }),
                ))
                .child(pref_pill(
                    "pr-pm-ff",
                    t("pull.ff_only"),
                    pull_mode == DefaultPullMode::FastForwardOnly,
                    p,
                    cx,
                    Box::new(|a, _, cx| {
                        a.settings.default_pull_mode = DefaultPullMode::FastForwardOnly;
                        a.persist_settings();
                        cx.notify();
                    }),
                )),
        )
        .child(pref_chk_row(
            "pr-pull-auto",
            t("prefs.pull_autostash"),
            pull_auto,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.pull_autostash = !a.settings.pull_autostash;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(pref_chk_row(
            "pr-fetch-prune",
            t("prefs.fetch_prune"),
            fetch_prune,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.fetch_prune = !a.settings.fetch_prune;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(pref_chk_row(
            "pr-fetch-tags",
            t("prefs.fetch_tags"),
            fetch_tags,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.fetch_tags = !a.settings.fetch_tags;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(div().h(px(1.0)).w_full().bg(border))
        .child(
            div()
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .child(t("prefs.push_heading")),
        )
        .child(pref_chk_row(
            "pr-confirm-push",
            t("prefs.confirm_before_push"),
            confirm_before_push,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.confirm_before_push = !a.settings.confirm_before_push;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(pref_chk_row(
            "pr-allow-force-push",
            t("prefs.allow_force_push"),
            allow_force_push,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.allow_force_push = !a.settings.allow_force_push;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(
            div()
                .pl(px(16.0))
                .text_color(muted)
                .child(t("prefs.allow_force_push_hint")),
        )
        .child(div().h(px(1.0)).w_full().bg(border))
        .child(subj_row)
        .child(pref_chk_row(
            "pr-autoref",
            t("prefs.auto_refresh"),
            auto_ref,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.auto_refresh_enabled = !a.settings.auto_refresh_enabled;
                a.persist_settings();
                cx.notify();
            }),
        ))
}
