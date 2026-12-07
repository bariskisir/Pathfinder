use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use crate::theme_bridge::color_to_hsla;
use crate::ui::format::file_state_icon_name;
use crate::ui::widgets::{danger_btn, modal_field, primary_btn, secondary_btn};
use crate::ui::working_tree::change_color;
use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::PathFinderPalette;
use pathfinder_git::FileChangeKind;

pub(super) fn render_discard_confirm(
    app: &mut PathFinderApp,
    paths: Vec<String>,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let sidebar_bg = color_to_hsla(p.sidebar_bg);
    let editor_bg = color_to_hsla(p.editor_bg);
    let hover = color_to_hsla(p.list_hover_bg);
    let accent = color_to_hsla(p.accent_blue);

    let to_head = app.discard_revert_to_head;
    let checked_set = app.discard_checked_paths.clone();
    let all_checked = !paths.is_empty() && paths.iter().all(|path| checked_set.contains(path));
    let selected_paths: Vec<String> = paths
        .iter()
        .filter(|path| checked_set.contains(*path))
        .cloned()
        .collect();
    let paths_all_toggle = paths.clone();
    let paths_stash = selected_paths.clone();
    let paths_discard = selected_paths;

    let status_kinds: Vec<FileChangeKind> = paths
        .iter()
        .map(|path| {
            app.active_tab()
                .and_then(|tab| tab.status.entries.iter().find(|e| &e.path == path))
                .map(pathfinder_git::FileStatusEntry::primary_change_kind)
                .unwrap_or(FileChangeKind::Modified)
        })
        .collect();

    let mut rows_box = div()
        .id("disc-files-list")
        .max_h(px(190.0))
        .min_h(px(110.0))
        .overflow_y_scrollbar()
        .bg(editor_bg)
        .flex()
        .flex_col();

    for (idx, (path, kind)) in paths.iter().zip(status_kinds).enumerate() {
        let is_checked = checked_set.contains(path);
        let (fname, rel_dir) = match path.rsplit_once('/') {
            Some((d, n)) => (n.to_string(), d.to_string()),
            None => (path.clone(), String::new()),
        };
        let p_tog = path.clone();
        let kind_col = change_color(kind, p);

        rows_box = rows_box.child(
            div()
                .id(SharedString::from(format!("disc-row-{idx}")))
                .h(px(24.0))
                .w_full()
                .px(px(8.0))
                .flex()
                .items_center()
                .gap(px(8.0))
                .cursor_pointer()
                .text_xs()
                .border_b_1()
                .border_color(border.opacity(0.4))
                .hover(move |s| s.bg(hover))
                .on_click(cx.listener(move |a, _, _, cx| {
                    if !a.discard_checked_paths.remove(&p_tog) {
                        a.discard_checked_paths.insert(p_tog.clone());
                    }
                    cx.notify();
                }))
                .child(
                    div()
                        .w(px(18.0))
                        .flex_shrink_0()
                        .text_color(if is_checked { accent } else { muted })
                        .child(if is_checked { "☑" } else { "☐" }),
                )
                .child(
                    div()
                        .w(px(220.0))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .gap(px(5.0))
                        .overflow_hidden()
                        .child(
                            Icon::new(file_state_icon_name(kind))
                                .size(px(13.0))
                                .text_color(kind_col),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(0.0))
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .text_color(fg)
                                .child(fname),
                        ),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .overflow_hidden()
                        .whitespace_nowrap()
                        .text_color(muted)
                        .child(rel_dir),
                ),
        );
    }

    (
        t("dialog.discard_title"),
        540.0,
        div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(
                div()
                    .pb(px(8.0))
                    .border_b_1()
                    .border_color(border)
                    .flex()
                    .items_start()
                    .justify_between()
                    .gap(px(12.0))
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .gap(px(4.0))
                            .child(
                                div()
                                    .text_base()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(fg)
                                    .child(t("discard.heading")),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(muted)
                                    .child(t("discard.subtitle")),
                            ),
                    )
                    .child(
                        div()
                            .w(px(34.0))
                            .h(px(34.0))
                            .rounded(px(4.0))
                            .bg(sidebar_bg)
                            .border_1()
                            .border_color(border)
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                Icon::new(IconName::Undo2)
                                    .size(px(18.0))
                                    .text_color(color_to_hsla(p.error_fg)),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(14.0))
                    .text_xs()
                    .child(div().text_color(muted).child(t("discard.revert_to")))
                    .child(
                        div()
                            .id("discard-to-head")
                            .debug_selector(|| "discard-to-head".to_string())
                            .cursor_pointer()
                            .text_color(if to_head { fg } else { muted })
                            .font_weight(if to_head {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::NORMAL
                            })
                            .on_click(cx.listener(|a, _, _, cx| {
                                a.discard_revert_to_head = true;
                                cx.notify();
                            }))
                            .child(format!("{} HEAD", if to_head { "◉" } else { "○" })),
                    )
                    .child(
                        div()
                            .id("discard-to-index")
                            .debug_selector(|| "discard-to-index".to_string())
                            .cursor_pointer()
                            .text_color(if !to_head { fg } else { muted })
                            .font_weight(if !to_head {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::NORMAL
                            })
                            .on_click(cx.listener(|a, _, _, cx| {
                                a.discard_revert_to_head = false;
                                cx.notify();
                            }))
                            .child(format!(
                                "{} {}",
                                if !to_head { "◉" } else { "○" },
                                t("discard.index_label")
                            )),
                    ),
            )
            .child(
                div()
                    .w_full()
                    .rounded(px(4.0))
                    .border_1()
                    .border_color(border)
                    .overflow_hidden()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .h(px(23.0))
                            .w_full()
                            .px(px(8.0))
                            .bg(sidebar_bg)
                            .border_b_1()
                            .border_color(border)
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(muted)
                            .child(
                                div()
                                    .id("disc-toggle-all")
                                    .w(px(18.0))
                                    .flex_shrink_0()
                                    .cursor_pointer()
                                    .text_color(if all_checked { accent } else { muted })
                                    .on_click(cx.listener(move |a, _, _, cx| {
                                        if all_checked {
                                            a.discard_checked_paths.clear();
                                        } else {
                                            a.discard_checked_paths =
                                                paths_all_toggle.iter().cloned().collect();
                                        }
                                        cx.notify();
                                    }))
                                    .child(if all_checked { "☑" } else { "☐" }),
                            )
                            .child(
                                div()
                                    .w(px(220.0))
                                    .flex_shrink_0()
                                    .child(t("files.col_name")),
                            )
                            .child(div().flex_1().child(t("discard.col_directory"))),
                    )
                    .child(rows_box),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .child(secondary_btn(
                        "disc-stash",
                        t("discard.backup_and_discard"),
                        p,
                        cx,
                        Box::new(move |a, _, cx| {
                            a.execute_discard_with_target(&paths_stash, to_head, true, cx);
                        }),
                    ))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(danger_btn(
                                "disc-ok",
                                t("toolbar.discard"),
                                p,
                                cx,
                                Box::new(move |a, _, cx| {
                                    a.execute_discard_with_target(
                                        &paths_discard,
                                        to_head,
                                        false,
                                        cx,
                                    );
                                }),
                            ))
                            .child(secondary_btn(
                                "m-cancel",
                                t("common.cancel"),
                                p,
                                cx,
                                Box::new(|a, _, cx| {
                                    a.modal = ActiveModal::None;
                                    cx.notify();
                                }),
                            )),
                    ),
            )
            .into_any_element(),
    )
}

pub(super) fn render_add_ignore_rule(
    app: &mut PathFinderApp,
    local_exclude: bool,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);

    (
        t("dialog.ignore_title"),
        460.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(modal_field(
                t("field.ignore_pattern"),
                &app.modal_input_1,
                muted,
            ))
            .child(
                div()
                    .id("ign-local")
                    .cursor_pointer()
                    .text_xs()
                    .text_color(fg)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.modal = ActiveModal::AddIgnoreRule {
                            local_exclude: !local_exclude,
                        };
                        cx.notify();
                    }))
                    .child(format!(
                        "{} {}",
                        if local_exclude { "☑" } else { "☐" },
                        t("ignore.local_exclude")
                    )),
            )
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(secondary_btn(
                        "m-cancel",
                        t("common.cancel"),
                        p,
                        cx,
                        Box::new(|a, _, cx| {
                            a.modal = ActiveModal::None;
                            cx.notify();
                        }),
                    ))
                    .child(primary_btn(
                        "ign-ok",
                        t("ignore.add_btn"),
                        p,
                        cx,
                        Box::new(move |a, _, cx| {
                            let pat = a.modal_input_1.read(cx).value().trim().to_string();
                            if pat.is_empty() {
                                let msg = a.t("toast.fields_required").to_string();
                                a.notify_toast(ToastKind::Warning, msg, cx);
                                return;
                            }
                            let busy = a.t("busy.adding_ignore").to_string();
                            let ok = a.t("toast.added_ignore").to_string();
                            a.modal = ActiveModal::None;
                            a.run_async_git_op(
                                busy,
                                ok,
                                move |repo| repo.add_ignore_rule(&pat, local_exclude),
                                cx,
                            );
                        }),
                    )),
            )
            .into_any_element(),
    )
}
