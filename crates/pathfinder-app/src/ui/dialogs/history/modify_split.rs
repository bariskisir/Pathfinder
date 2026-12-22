use crate::state::{ActiveModal, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{primary_btn, secondary_btn};
use gpui_kit::{Context, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder as _, px};
use pathfinder_core::PathFinderPalette;

pub(super) struct ModifySplitDialogArgs {
    pub hash: String,
    pub short_hash: String,
    pub subject: String,
    pub split: bool,
    pub is_published: bool,
}

/// Renders the confirmation/safety dialog for Modify Commit or Split Commit.
pub(super) fn render_modify_or_split_commit(
    app: &PathFinderApp,
    args: ModifySplitDialogArgs,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let ModifySplitDialogArgs {
        hash,
        short_hash,
        subject,
        split,
        is_published,
    } = args;
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let box_bg = color_to_hsla(p.sidebar_bg);
    let warn_bg = color_to_hsla(p.warning_bg);
    let warn_fg = color_to_hsla(p.warning_fg);

    let blocked = is_published && !app.settings.allow_modifying_pushed_commits;
    let title = if split {
        t("dialog.split_commit_title")
    } else {
        t("dialog.modify_commit_title")
    };
    let desc = if split {
        t("dialog.split_commit_desc")
    } else {
        t("dialog.modify_commit_desc")
    };

    (
        title.clone(),
        480.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(
                div()
                    .p(px(8.0))
                    .rounded(px(4.0))
                    .bg(box_bg)
                    .text_xs()
                    .text_color(fg)
                    .child(format!("{short_hash} — {subject}")),
            )
            .child(div().text_xs().text_color(muted).child(desc))
            .when(is_published, |el| {
                el.child(
                    div()
                        .p(px(8.0))
                        .rounded(px(4.0))
                        .bg(warn_bg)
                        .text_xs()
                        .text_color(warn_fg)
                        .child(if blocked {
                            t("dialog.commit_published_blocked")
                        } else {
                            t("dialog.commit_published_warning")
                        }),
                )
            })
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(secondary_btn(
                        "ms-cancel",
                        t("common.cancel"),
                        p,
                        cx,
                        Box::new(|a, _, cx| {
                            a.modal = ActiveModal::None;
                            cx.notify();
                        }),
                    ))
                    .when(!blocked, |el| {
                        let h = hash.clone();
                        el.child(primary_btn(
                            "ms-confirm",
                            title,
                            p,
                            cx,
                            Box::new(move |a, _, cx| {
                                a.execute_modify_or_split_commit_async(h.clone(), split, cx);
                            }),
                        ))
                    }),
            )
            .into_any_element(),
    )
}
