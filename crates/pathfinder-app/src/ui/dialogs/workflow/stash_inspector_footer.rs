use crate::state::{ActiveModal, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{primary_btn, secondary_btn};
use gpui_kit::{Context, IntoElement, ParentElement, Styled, div, px};
use pathfinder_core::{Catalog, PathFinderPalette};

pub(super) fn render_stash_footer(
    selector: String,
    message: String,
    hide_file_list: bool,
    show_paths: bool,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let t = |k: &str| cat.t(k).to_string();
    let border = color_to_hsla(p.border);
    let (s_apply, s_pop, s_drop, m_drop) = (selector.clone(), selector.clone(), selector, message);
    let hide_files_btn = if hide_file_list {
        primary_btn(
            "si-hide-files",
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
            "si-hide-files",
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
            "si-show-paths",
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
            "si-show-paths",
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
                    "si-apply",
                    t("ctx.stash.apply"),
                    p,
                    cx,
                    Box::new(move |a, _, cx| {
                        a.modal = ActiveModal::None;
                        a.apply_stash(&s_apply, cx);
                    }),
                ))
                .child(secondary_btn(
                    "si-pop",
                    t("ctx.stash.pop"),
                    p,
                    cx,
                    Box::new(move |a, _, cx| {
                        a.modal = ActiveModal::None;
                        a.pop_stash(&s_pop, cx);
                    }),
                ))
                .child(secondary_btn(
                    "si-drop",
                    t("ctx.stash.drop"),
                    p,
                    cx,
                    Box::new(move |a, _, cx| {
                        a.modal = ActiveModal::DropStashConfirm {
                            selector: s_drop.clone(),
                            message: m_drop.clone(),
                        };
                        cx.notify();
                    }),
                )),
        )
        .child(primary_btn(
            "si-close",
            t("common.close"),
            p,
            cx,
            Box::new(|a, _, cx| {
                a.modal = ActiveModal::None;
                cx.notify();
            }),
        ))
}
