use super::commands_pull_push::render_pull_push_defaults;
use super::controls::{pref_chk_row, pref_pill, pref_section_heading};
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use gpui_kit::{Context, InteractiveElement, IntoElement, ParentElement, Styled, div, px};
use pathfinder_core::{CommitCommentMode, PathFinderPalette};

/// `Commands` page matching Screenshot 133:
/// Commit options, Push (with `pr-allow-force-push`!), Pull & Fetch defaults, Refresh & Checkout.
pub(super) fn render(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let comment_mode = app.settings.commit_comment_mode;

    div()
        .id("prefs-git-body")
        .w_full()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .text_xs()
        .text_color(fg)
        .child(pref_section_heading(t("prefs.commit_heading"), p))
        .child(pref_chk_row(
            "pr-cmt-guides",
            t("prefs.commit_line_guides"),
            app.settings.commit_line_length_guides,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.commit_line_length_guides = !a.settings.commit_line_length_guides;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(pref_chk_row(
            "pr-cmt-strip-ws",
            t("prefs.commit_strip_ws"),
            app.settings.commit_strip_whitespace,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.commit_strip_whitespace = !a.settings.commit_strip_whitespace;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .child(
                    div()
                        .text_color(muted)
                        .child(t("prefs.commit_comment_mode")),
                )
                .child(pref_pill(
                    "pr-cmode-keep",
                    t("prefs.comment_keep"),
                    comment_mode == CommitCommentMode::KeepAsIs,
                    p,
                    cx,
                    Box::new(|a, _, cx| {
                        a.settings.commit_comment_mode = CommitCommentMode::KeepAsIs;
                        a.persist_settings();
                        cx.notify();
                    }),
                ))
                .child(pref_pill(
                    "pr-cmode-ask",
                    t("prefs.comment_ask"),
                    comment_mode == CommitCommentMode::Ask,
                    p,
                    cx,
                    Box::new(|a, _, cx| {
                        a.settings.commit_comment_mode = CommitCommentMode::Ask;
                        a.persist_settings();
                        cx.notify();
                    }),
                ))
                .child(pref_pill(
                    "pr-cmode-strip",
                    t("prefs.comment_strip"),
                    comment_mode == CommitCommentMode::Strip,
                    p,
                    cx,
                    Box::new(|a, _, cx| {
                        a.settings.commit_comment_mode = CommitCommentMode::Strip;
                        a.persist_settings();
                        cx.notify();
                    }),
                )),
        )
        .child(render_pull_push_defaults(app, p, cx))
        .child(pref_section_heading(t("prefs.refresh_heading"), p))
        .child(pref_chk_row(
            "pr-detect-renames",
            t("prefs.detect_renames"),
            app.settings.detect_renames,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.detect_renames = !a.settings.detect_renames;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(pref_chk_row(
            "pr-detect-renames-untr",
            t("prefs.detect_renames_untracked"),
            app.settings.detect_renames_untracked,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.detect_renames_untracked = !a.settings.detect_renames_untracked;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(pref_chk_row(
            "pr-warn-submod",
            t("prefs.warn_submodule_config"),
            app.settings.warn_submodule_config,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.warn_submodule_config = !a.settings.warn_submodule_config;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(pref_chk_row(
            "pr-allow-modify-pushed",
            t("prefs.allow_modify_pushed"),
            app.settings.allow_modifying_pushed_commits,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.allow_modifying_pushed_commits =
                    !a.settings.allow_modifying_pushed_commits;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(pref_chk_row(
            "pr-confirm-pick-revert",
            t("prefs.confirm_pick_or_revert"),
            app.settings.confirm_pick_or_revert,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.confirm_pick_or_revert = !a.settings.confirm_pick_or_revert;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(pref_chk_row(
            "pr-autofetch-inactive",
            t("prefs.autofetch_inactive"),
            app.settings.auto_fetch_inactive_repositories,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.auto_fetch_inactive_repositories =
                    !a.settings.auto_fetch_inactive_repositories;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .into_any_element()
}
