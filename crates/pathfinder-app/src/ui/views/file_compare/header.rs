use super::FileCompareViewData;
use crate::state::{HoveredGutterBlock, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::views::diff_gutter::render_gutter_hover_hint;
use crate::ui::working_tree::changes::underlined_toggle;
use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::{
    AnyElement, Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder as _, px, rems,
};
use pathfinder_core::{Catalog, PathFinderPalette};
use pathfinder_git::DiffScope;

fn fc_tb_btn(
    id: &'static str,
    icon: IconName,
    label: String,
    icon_color: gpui_kit::Hsla,
    active: bool,
    p: &PathFinderPalette,
) -> gpui_kit::Stateful<gpui_kit::Div> {
    let fg = color_to_hsla(p.tab_active_fg);
    let hover = color_to_hsla(p.list_hover_bg);
    let active_bg = color_to_hsla(p.widget_bg);
    div()
        .id(id)
        .debug_selector(move || id.to_string())
        .min_w(px(46.0))
        .h(px(42.0))
        .px(px(7.0))
        .rounded(px(4.0))
        .cursor_pointer()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(2.0))
        .bg(if active {
            active_bg
        } else {
            gpui_kit::transparent_black()
        })
        .hover(move |s| s.bg(hover))
        .child(Icon::new(icon).size(px(15.0)).text_color(icon_color))
        .child(
            div()
                .text_size(rems(0.625))
                .text_color(fg)
                .whitespace_nowrap()
                .child(label),
        )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_top_header(
    data: &FileCompareViewData,
    _additions: usize,
    _deletions: usize,
    total_changes: usize,
    active_change_idx: usize,
    can_edit_right: bool,
    has_unsaved_edits: bool,
    ignore_ws: bool,
    no_changes_lbl: &str,
    hovered: Option<&HoveredGutterBlock>,
    p: &PathFinderPalette,
    cat: &Catalog,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let fg = color_to_hsla(p.tab_active_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let title_bg = color_to_hsla(p.title_bar_bg);
    let panel_bg = color_to_hsla(p.panel_bg);
    let widget_bg = color_to_hsla(p.widget_bg);
    let hover = color_to_hsla(p.list_hover_bg);

    let path_reload = data.path.clone();

    let menu_item = |id: &'static str, label: String| {
        div()
            .id(id)
            .px(px(6.0))
            .py(px(2.0))
            .rounded(px(3.0))
            .cursor_pointer()
            .text_xs()
            .text_color(fg)
            .hover(move |s| s.bg(hover))
            .child(label)
    };

    // Compact 5-item File Compare menu bar (`File | Edit | View | Go To | Window`)
    let menu_strip = div()
        .h(px(24.0))
        .w_full()
        .px(px(6.0))
        .bg(title_bg)
        .border_b_1()
        .border_color(border)
        .flex()
        .items_center()
        .gap(px(2.0))
        .child(
            menu_item("fc-menu-file", cat.t("menu.file").to_string()).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.open_file_compare(Some(path_reload.clone()), cx);
                },
            )),
        )
        .child(
            menu_item("fc-menu-edit", cat.t("menu.edit").to_string()).on_click(cx.listener(
                move |this, _, w, cx| {
                    if can_edit_right {
                        this.toggle_file_compare_edit_right(w, cx);
                    }
                },
            )),
        )
        .child(
            menu_item("fc-menu-view", cat.t("menu.view").to_string())
                .on_click(cx.listener(|this, _, _, cx| this.toggle_file_compare_compact(cx))),
        )
        .child(
            menu_item("fc-menu-goto", cat.t("menu.goto").to_string())
                .on_click(cx.listener(|this, _, _, cx| this.navigate_file_compare_change(1, cx))),
        )
        .child(
            menu_item("fc-menu-window", cat.t("menu.window").to_string())
                .on_click(cx.listener(|this, _, _, cx| this.close_special_view(cx))),
        );

    let stage_tb: Option<AnyElement> = match data.scope {
        DiffScope::IndexVsHead => Some(
            fc_tb_btn(
                "fc-unstage-file",
                IconName::Minus,
                cat.t("changes.unstage_file").to_string(),
                color_to_hsla(p.warning_fg),
                false,
                p,
            )
            .on_click(cx.listener(|this, _, _, cx| this.file_compare_unstage_file(cx)))
            .into_any_element(),
        ),
        DiffScope::WorkingTreeVsIndex | DiffScope::WorkingTreeVsHead => Some(
            fc_tb_btn(
                "fc-stage-file",
                IconName::Plus,
                cat.t("changes.stage_file").to_string(),
                color_to_hsla(p.git_added),
                false,
                p,
            )
            .on_click(cx.listener(|this, _, _, cx| this.file_compare_stage_file(cx)))
            .into_any_element(),
        ),
        DiffScope::Commit(_) | DiffScope::Range { .. } => None,
    };

    let save_lbl = if has_unsaved_edits {
        format!("• {}", cat.t("common.save"))
    } else {
        cat.t("common.save").to_string()
    };
    let edit_lbl = if data.editing_right {
        cat.t("compare.btn").to_string()
    } else {
        cat.t("compare.edit_right").to_string()
    };
    let change_counter = if total_changes > 0 {
        let cur_s = (active_change_idx + 1).to_string();
        let tot_s = total_changes.to_string();
        cat.tf(
            "compare.change_counter",
            &[("current", &cur_s), ("total", &tot_s)],
        )
    } else {
        no_changes_lbl.to_string()
    };
    let path_reload_btn = data.path.clone();

    let sep = || div().w(px(1.0)).h(px(28.0)).mx(px(3.0)).bg(border);

    // Icon-above-label toolbar matching Screenshot 184
    let toolbar = div()
        .h(px(48.0))
        .w_full()
        .px(px(8.0))
        .bg(panel_bg)
        .border_b_1()
        .border_color(border)
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(2.0))
                .when(can_edit_right && data.editing_right, |el| {
                    el.child(
                        fc_tb_btn(
                            "fc-save-right",
                            IconName::Save,
                            save_lbl.clone(),
                            if has_unsaved_edits { accent } else { fg },
                            has_unsaved_edits,
                            p,
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.save_file_compare_right(cx))),
                    )
                })
                .child(
                    fc_tb_btn(
                        "fc-reload",
                        IconName::RefreshCw,
                        cat.t("compare.reload").to_string(),
                        muted,
                        false,
                        p,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.open_file_compare(Some(path_reload_btn.clone()), cx);
                    })),
                )
                .child(sep())
                .child(
                    fc_tb_btn(
                        "fc-prev-change",
                        IconName::ArrowUp,
                        cat.t("compare.prev_change").to_string(),
                        fg,
                        false,
                        p,
                    )
                    .on_click(
                        cx.listener(|this, _, _, cx| this.navigate_file_compare_change(-1, cx)),
                    ),
                )
                .child(
                    fc_tb_btn(
                        "fc-next-change",
                        IconName::ArrowDown,
                        cat.t("compare.next_change").to_string(),
                        fg,
                        false,
                        p,
                    )
                    .on_click(
                        cx.listener(|this, _, _, cx| this.navigate_file_compare_change(1, cx)),
                    ),
                )
                .child(sep())
                .when(can_edit_right, |el| {
                    el.child(
                        fc_tb_btn(
                            "fc-toggle-edit",
                            IconName::FilePen,
                            edit_lbl.clone(),
                            if data.editing_right { accent } else { fg },
                            data.editing_right,
                            p,
                        )
                        .on_click(cx.listener(|this, _, w, cx| {
                            this.toggle_file_compare_edit_right(w, cx);
                        })),
                    )
                })
                .when_some(stage_tb, gpui_kit::ParentElement::child),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.0))
                .flex()
                .items_center()
                .justify_center()
                .gap(px(8.0))
                .overflow_hidden()
                .child(
                    div()
                        .px(px(6.0))
                        .py(px(2.0))
                        .rounded(px(3.0))
                        .bg(if total_changes > 0 {
                            color_to_hsla(p.diff_hunk_bg)
                        } else {
                            widget_bg
                        })
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(if total_changes > 0 {
                            color_to_hsla(p.diff_hunk_fg)
                        } else {
                            muted
                        })
                        .whitespace_nowrap()
                        .child(change_counter),
                )
                .when_some(
                    render_gutter_hover_hint(
                        hovered,
                        &["fc", "fc_ed"],
                        "fc-gutter-hover-hint",
                        p,
                        cat,
                    ),
                    gpui_kit::ParentElement::child,
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .flex_shrink_0()
                .gap(px(3.0))
                .child(underlined_toggle(
                    "fc-compact",
                    if data.compact {
                        cat.t("changes.compact").to_string()
                    } else {
                        cat.t("changes.full_file").to_string()
                    },
                    data.compact,
                    p,
                    cx,
                    Box::new(PathFinderApp::toggle_file_compare_compact),
                ))
                .child(underlined_toggle(
                    "fc-wrap",
                    cat.t("changes.word_wrap").to_string(),
                    data.word_wrap,
                    p,
                    cx,
                    Box::new(PathFinderApp::toggle_file_compare_word_wrap),
                ))
                .child(underlined_toggle(
                    "fc-ws",
                    cat.t("changes.ignore_ws").to_string(),
                    ignore_ws,
                    p,
                    cx,
                    Box::new(PathFinderApp::toggle_file_compare_ignore_ws),
                ))
                .child(div().w(px(1.0)).h(px(16.0)).mx(px(2.0)).bg(border))
                .child(
                    div()
                        .id("fc-close")
                        .debug_selector(|| "fc-close".to_string())
                        .px(px(6.0))
                        .py(px(3.0))
                        .rounded(px(3.0))
                        .cursor_pointer()
                        .text_xs()
                        .text_color(muted)
                        .hover(move |s| s.bg(hover).text_color(fg))
                        .on_click(cx.listener(|this, _, _, cx| this.close_special_view(cx)))
                        .child(cat.t("common.close").to_string()),
                ),
        );

    div()
        .w_full()
        .flex()
        .flex_col()
        .child(menu_strip)
        .child(toolbar)
}
