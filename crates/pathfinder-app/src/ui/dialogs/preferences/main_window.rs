use super::controls::{pref_chk_row, pref_pill, pref_section_heading};
use super::main_window_filters::render_filters_and_reset;
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use gpui_kit::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::{PathFinderPalette, Perspective, WorkingTreeJournalPosition};

/// `Main Window` page matching Screenshot 132:
/// 3 perspective mode cards (`Standard`, `Log Graph`, `Working Tree`),
/// `Reopen last used repositories on startup`, Pane Visibility, and File Filter defaults.
pub(super) fn render(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::AnyElement {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let card_bg = color_to_hsla(p.sidebar_bg);
    let pv = app.settings.pane_visibility.clone();
    let default_persp = app.settings.default_perspective;

    let mode_card = |id: &'static str,
                     title: String,
                     desc: String,
                     target: Perspective,
                     cx: &mut Context<PathFinderApp>| {
        let on = default_persp == target;
        div()
            .id(id)
            .debug_selector(move || id.to_string())
            .w_full()
            .min_w(px(0.0))
            .overflow_hidden()
            .px(px(8.0))
            .py(px(6.0))
            .rounded(px(5.0))
            .bg(card_bg)
            .border_1()
            .border_color(if on { accent } else { border })
            .cursor_pointer()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .on_click(cx.listener(move |a, _, _, cx| {
                a.settings.default_perspective = target;
                a.persist_settings();
                a.set_perspective(target, cx);
            }))
            .child(
                div()
                    .w_full()
                    .min_w(px(0.0))
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .child(
                        div()
                            .w(px(10.0))
                            .h(px(10.0))
                            .flex_shrink_0()
                            .rounded(px(5.0))
                            .border_1()
                            .border_color(if on { accent } else { border })
                            .bg(if on {
                                accent
                            } else {
                                gpui_kit::transparent_black()
                            }),
                    )
                    .child(
                        div()
                            .text_size(gpui_kit::rems(0.75))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(fg)
                            .child(title),
                    ),
            )
            .child(
                div()
                    .pl(px(16.0))
                    .text_size(gpui_kit::rems(0.6875))
                    .text_color(muted)
                    .child(desc),
            )
    };

    div()
        .id("prefs-ws-body")
        .w_full()
        .min_w(px(0.0))
        .overflow_hidden()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .text_xs()
        .text_color(fg)
        .child(pref_section_heading(t("prefs.default_perspective"), p))
        .child(
            div()
                .w_full()
                .min_w(px(0.0))
                .flex()
                .flex_col()
                .gap(px(5.0))
                .child(mode_card(
                    "pr-mw-standard",
                    t("prefs.mode_standard"),
                    t("prefs.mode_standard_desc"),
                    Perspective::Workflow,
                    cx,
                ))
                .child(mode_card(
                    "pr-mw-log",
                    t("prefs.mode_log_graph"),
                    t("prefs.mode_log_graph_desc"),
                    Perspective::LogGraph,
                    cx,
                ))
                .child(mode_card(
                    "pr-mw-wt",
                    t("prefs.mode_working_tree"),
                    t("prefs.mode_working_tree_desc"),
                    Perspective::WorkingTree,
                    cx,
                )),
        )
        .child(pref_chk_row(
            "pr-reopen-last",
            t("prefs.reopen_last_repos"),
            app.settings.reopen_last_repos,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.reopen_last_repos = !a.settings.reopen_last_repos;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(pref_chk_row(
            "pr-confirm-exit",
            t("prefs.confirm_before_exit"),
            app.settings.confirm_before_exit,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.confirm_before_exit = !a.settings.confirm_before_exit;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(pref_chk_row(
            "pr-show-repo-path",
            t("prefs.show_repository_path"),
            app.settings.show_repository_path,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.show_repository_path = !a.settings.show_repository_path;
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
                        .child(t("prefs.journal_position_heading")),
                )
                .child(pref_pill(
                    "pr-jpos-right",
                    t("prefs.journal_position_right"),
                    app.settings.working_tree_journal_position == WorkingTreeJournalPosition::Right,
                    p,
                    cx,
                    Box::new(|a, _, cx| {
                        a.settings.working_tree_journal_position =
                            WorkingTreeJournalPosition::Right;
                        a.persist_settings();
                        cx.notify();
                    }),
                ))
                .child(pref_pill(
                    "pr-jpos-bottom",
                    t("prefs.journal_position_bottom"),
                    app.settings.working_tree_journal_position
                        == WorkingTreeJournalPosition::Bottom,
                    p,
                    cx,
                    Box::new(|a, _, cx| {
                        a.settings.working_tree_journal_position =
                            WorkingTreeJournalPosition::Bottom;
                        a.persist_settings();
                        cx.notify();
                    }),
                )),
        )
        .child(pref_section_heading(t("prefs.panes_heading"), p))
        .child(pref_chk_row(
            "pr-pv-repos",
            t("menu.view.pane_repos"),
            pv.repositories,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.pane_visibility.repositories = !a.settings.pane_visibility.repositories;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(pref_chk_row(
            "pr-pv-br",
            t("menu.view.pane_branches"),
            pv.branches,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.pane_visibility.branches = !a.settings.pane_visibility.branches;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(pref_chk_row(
            "pr-pv-files",
            t("menu.view.pane_files"),
            pv.files,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.pane_visibility.files = !a.settings.pane_visibility.files;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(pref_chk_row(
            "pr-pv-chg",
            t("menu.view.pane_changes"),
            pv.changes,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.pane_visibility.changes = !a.settings.pane_visibility.changes;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(pref_chk_row(
            "pr-pv-cmt",
            t("menu.view.pane_commit"),
            pv.commit,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.pane_visibility.commit = !a.settings.pane_visibility.commit;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(pref_chk_row(
            "pr-pv-jrn",
            t("menu.view.pane_journal"),
            pv.journal,
            p,
            cx,
            Box::new(|a, _, cx| {
                a.settings.pane_visibility.journal = !a.settings.pane_visibility.journal;
                a.persist_settings();
                cx.notify();
            }),
        ))
        .child(pref_chk_row(
            "pr-pv-out",
            t("menu.view.pane_output"),
            pv.output,
            p,
            cx,
            Box::new(|a, _, cx| a.toggle_output_pane(cx)),
        ))
        .child(div().h(px(1.0)).w_full().bg(border))
        .child(render_filters_and_reset(app, p, cx))
        .into_any_element()
}
