use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{primary_btn, secondary_btn};
use gpui_kit::{Context, InteractiveElement, IntoElement, ParentElement, Styled, div, px};
use pathfinder_core::{Catalog, PathFinderPalette};
use pathfinder_git::ResetMode;

pub(super) fn render_footer(
    hash: &str,
    subject: &str,
    hide_file_list: bool,
    show_paths: bool,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let t = |k: &str| cat.t(k).to_string();
    let border = color_to_hsla(p.border);

    let h_log = hash.to_string();
    let h_co = hash.to_string();
    let h_cp = hash.to_string();
    let s_cp = subject.to_string();
    let h_rv = hash.to_string();
    let s_rv = subject.to_string();
    let h_rst = hash.to_string();
    let h_sha = hash.to_string();

    let hide_files_btn = if hide_file_list {
        primary_btn(
            "ci-hide-files",
            t("commit_file.hide_file_list"),
            p,
            cx,
            Box::new(|a, _, cx| {
                a.ci_hide_file_list = !a.ci_hide_file_list;
                a.settings.ci_hide_file_list = a.ci_hide_file_list;
                a.persist_settings();
                cx.notify();
            }),
        )
    } else {
        secondary_btn(
            "ci-hide-files",
            t("commit_file.hide_file_list"),
            p,
            cx,
            Box::new(|a, _, cx| {
                a.ci_hide_file_list = !a.ci_hide_file_list;
                a.settings.ci_hide_file_list = a.ci_hide_file_list;
                a.persist_settings();
                cx.notify();
            }),
        )
    };

    let show_paths_btn = if show_paths {
        primary_btn(
            "ci-show-paths",
            t("commit_file.show_paths"),
            p,
            cx,
            Box::new(|a, _, cx| {
                a.ci_show_file_paths = !a.ci_show_file_paths;
                a.settings.ci_show_file_paths = a.ci_show_file_paths;
                a.persist_settings();
                cx.notify();
            }),
        )
    } else {
        secondary_btn(
            "ci-show-paths",
            t("commit_file.show_paths"),
            p,
            cx,
            Box::new(|a, _, cx| {
                a.ci_show_file_paths = !a.ci_show_file_paths;
                a.settings.ci_show_file_paths = a.ci_show_file_paths;
                a.persist_settings();
                cx.notify();
            }),
        )
    };

    div()
        .flex_shrink_0()
        .pt(px(6.0))
        .border_t_1()
        .border_color(border)
        .flex()
        .items_center()
        .justify_between()
        .gap(px(6.0))
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(6.0))
                .child(hide_files_btn)
                .child(show_paths_btn)
                .child(secondary_btn(
                    "ci-log",
                    t("ctx.commit.reveal_log"),
                    p,
                    cx,
                    Box::new(move |a, _, cx| {
                        a.reveal_commit_in_log(h_log.clone(), cx);
                    }),
                ))
                .child(secondary_btn(
                    "ci-co",
                    t("common.checkout"),
                    p,
                    cx,
                    Box::new(move |a, _, cx| {
                        a.modal = ActiveModal::None;
                        a.checkout_ref(&h_co, cx);
                    }),
                ))
                .child(secondary_btn(
                    "ci-cp",
                    t("ctx.commit.cherry_pick"),
                    p,
                    cx,
                    Box::new(move |a, _, cx| {
                        a.modal = ActiveModal::CherryPickOptions {
                            hash: h_cp.clone(),
                            subject: s_cp.clone(),
                            no_commit: false,
                            append_sha: false,
                        };
                        cx.notify();
                    }),
                ))
                .child(secondary_btn(
                    "ci-rv",
                    t("ctx.commit.revert"),
                    p,
                    cx,
                    Box::new(move |a, _, cx| {
                        a.modal = ActiveModal::RevertOptions {
                            hash: h_rv.clone(),
                            subject: s_rv.clone(),
                            no_commit: false,
                        };
                        cx.notify();
                    }),
                ))
                .child(secondary_btn(
                    "ci-rst",
                    t("log.reset"),
                    p,
                    cx,
                    Box::new(move |a, w, cx| {
                        a.open_modal_with_defaults(
                            ActiveModal::ResetToRef {
                                target: h_rst.clone(),
                                mode: ResetMode::Mixed,
                            },
                            ("Ref", &h_rst),
                            ("", ""),
                            ("", ""),
                            w,
                            cx,
                        );
                    }),
                ))
                .child(secondary_btn(
                    "ci-sha",
                    t("ctx.commit.copy_sha"),
                    p,
                    cx,
                    Box::new(move |a, _, cx| {
                        cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(h_sha.clone()));
                        let msg = a.tf("toast.copied", &[("value", &h_sha)]);
                        a.notify_toast(ToastKind::Info, msg, cx);
                    }),
                )),
        )
        .child(
            div()
                .debug_selector(|| "ci-close".to_string())
                .child(primary_btn(
                    "ci-close",
                    t("common.close"),
                    p,
                    cx,
                    Box::new(|a, _, cx| {
                        a.modal = ActiveModal::None;
                        cx.notify();
                    }),
                )),
        )
}
