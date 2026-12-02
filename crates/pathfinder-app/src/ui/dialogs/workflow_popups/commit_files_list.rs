use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::{Catalog, PathFinderPalette};
use std::collections::HashSet;

pub(super) fn render_files_section(
    changed_files: &[(String, &'static str, bool)],
    checked_set: &HashSet<String>,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let btn_bg = color_to_hsla(p.sidebar_bg);
    let hover = color_to_hsla(p.list_hover_bg);

    let checked_cnt = changed_files
        .iter()
        .filter(|(path, _, _)| checked_set.contains(path))
        .count();
    let total_cnt = changed_files.len();

    let mut files_list = div()
        .id("cd-files-scroll")
        .max_h(px(145.0))
        .overflow_y_scrollbar()
        .p(px(6.0))
        .rounded(px(4.0))
        .bg(btn_bg)
        .border_1()
        .border_color(border)
        .flex()
        .flex_col()
        .gap(px(2.0));

    if changed_files.is_empty() {
        files_list = files_list.child(
            div()
                .text_xs()
                .text_color(muted)
                .child(t("commit.no_staged_hint")),
        );
    } else {
        for (i, (path, badge, is_staged)) in changed_files.iter().take(400).enumerate() {
            let is_on = checked_set.contains(path);
            let p_toggle = path.clone();
            files_list = files_list.child(
                div()
                    .id(SharedString::from(format!("cd-file-{i}")))
                    .px(px(4.0))
                    .py(px(2.0))
                    .rounded(px(3.0))
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover))
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .font_family("Consolas")
                    .text_xs()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(tab) = this.active_tab_mut()
                            && !tab.commit_checked_files.remove(&p_toggle)
                        {
                            tab.commit_checked_files.insert(p_toggle.clone());
                        }
                        cx.notify();
                    }))
                    .child(
                        div()
                            .text_color(if is_on { accent } else { muted })
                            .child(if is_on { "☑" } else { "☐" }),
                    )
                    .child(
                        div()
                            .w(px(14.0))
                            .font_weight(gpui_kit::FontWeight::BOLD)
                            .text_color(if *is_staged {
                                color_to_hsla(p.git_added)
                            } else {
                                color_to_hsla(p.git_modified)
                            })
                            .child(*badge),
                    )
                    .child(
                        div()
                            .flex_1()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_color(if is_on { fg } else { muted })
                            .child(path.clone()),
                    ),
            );
        }
    }

    div()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .text_xs()
                .text_color(muted)
                .child(format!(
                    "{} ({checked_cnt}/{total_cnt})",
                    t("commit.files_to_commit")
                ))
                .child(
                    div()
                        .flex()
                        .gap(px(8.0))
                        .child(
                            div()
                                .id("cd-sel-all")
                                .cursor_pointer()
                                .text_color(accent)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    if let Some(tab) = this.active_tab_mut() {
                                        tab.commit_checked_files.clear();
                                        for e in &tab.status.entries {
                                            if !e.is_unchanged() && !e.is_ignored() {
                                                tab.commit_checked_files.insert(e.path.clone());
                                            }
                                        }
                                    }
                                    cx.notify();
                                }))
                                .child(t("common.select_all")),
                        )
                        .child(
                            div()
                                .id("cd-desel-all")
                                .cursor_pointer()
                                .text_color(muted)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    if let Some(tab) = this.active_tab_mut() {
                                        tab.commit_checked_files.clear();
                                    }
                                    cx.notify();
                                }))
                                .child(t("common.deselect_all")),
                        )
                        .child(
                            div()
                                .id("cd-sel-staged")
                                .cursor_pointer()
                                .text_color(fg)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    if let Some(tab) = this.active_tab_mut() {
                                        tab.commit_checked_files.clear();
                                        for e in &tab.status.entries {
                                            if e.is_staged() {
                                                tab.commit_checked_files.insert(e.path.clone());
                                            }
                                        }
                                    }
                                    cx.notify();
                                }))
                                .child(t("commit.staged_only")),
                        ),
                ),
        )
        .child(files_list)
}
