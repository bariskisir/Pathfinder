#[path = "appearance/appearance.rs"]
mod appearance;
#[path = "appearance/appearance_scale.rs"]
mod appearance_scale;
#[path = "appearance/appearance_theme.rs"]
mod appearance_theme;
#[path = "tools/commands.rs"]
mod commands;
#[path = "tools/commands_pull_push.rs"]
mod commands_pull_push;
#[path = "tools/commands_subpages.rs"]
mod commands_subpages;
mod controls;
#[path = "tools/diff_conflict_tools.rs"]
mod diff_conflict_tools;
#[path = "tools/editors.rs"]
mod editors;
#[path = "tools/external_tools.rs"]
mod external_tools;
mod git_config;
#[path = "advanced/low_level.rs"]
mod low_level;
#[path = "advanced/low_level_props.rs"]
mod low_level_props;
#[path = "appearance/main_window.rs"]
mod main_window;
#[path = "appearance/main_window_filters.rs"]
mod main_window_filters;
mod search;
mod shortcuts;
#[path = "advanced/telemetry.rs"]
mod telemetry;
mod tree;
mod tree_nodes;
#[path = "advanced/updates.rs"]
mod updates;

use crate::foundation::PathFinderPalette;
use crate::state::{PathFinderApp, PrefsTab};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{primary_btn, secondary_btn};
use gpui_kit::component::scroll::Scrollbar;
use gpui_kit::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement, SharedString, StatefulInteractiveElement,
    Styled, Window, div, px,
};

pub fn render(
    app: &mut PathFinderApp,
    active_tab: PrefsTab,
    window: &Window,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let cat = app.catalog.clone();
    let fg = color_to_hsla(p.tab_active_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);

    let nav = tree::render_prefs_tree(app, active_tab, p, &cat, cx);
    let page_title = tree::prefs_page_title(active_tab, &cat);

    let content: gpui_kit::AnyElement = match active_tab {
        PrefsTab::Workspace => main_window::render(app, p, cx),
        PrefsTab::Git => commands::render(app, p, cx),
        PrefsTab::StandardWindow => commands_subpages::render_standard_window(app, p, cx),
        PrefsTab::LogWorkingTree => commands_subpages::render_log_wt(app, p, cx),
        PrefsTab::LogOptions => commands_subpages::render_log_options(app, p, cx),
        PrefsTab::BackgroundCommands => commands_subpages::render_background_commands(app, p, cx),
        PrefsTab::GitExecutable => commands_subpages::render_git_executable(app, p, cx),
        PrefsTab::GitConfig => git_config::render(app, p, cx),
        PrefsTab::Authentication => commands_subpages::render_authentication(app, p, cx),
        PrefsTab::Appearance => appearance::render(app, p, cx),
        PrefsTab::Diff => editors::render(app, p, cx),
        PrefsTab::Shortcuts => shortcuts::render(app, p, cx),
        PrefsTab::ExternalTools => external_tools::render(app, p, cx),
        PrefsTab::DiffTools => diff_conflict_tools::render_diff_tools(app, p, cx),
        PrefsTab::ConflictSolvers => diff_conflict_tools::render_conflict_solvers(app, p, cx),
        PrefsTab::Telemetry => telemetry::render(app, p, cx),
        PrefsTab::Updates => updates::render(app, p, cx),
        PrefsTab::LowLevel => low_level::render(app, p, cx),
    };

    let scroll_handle = app.prefs_scroll_handle.clone();
    let prefs_h = (f32::from(window.viewport_size().height) - 120.0).clamp(280.0, 540.0);

    div()
        .w_full()
        .min_w_0()
        .h(px(prefs_h))
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div().flex_1().min_h(px(0.0)).w_full().flex().gap(px(14.0)).child(nav).child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .overflow_hidden()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(
                        div()
                            .pb(px(6.0))
                            .border_b_1()
                            .border_color(border)
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(fg)
                            .child(page_title),
                    )
                    .child(
                        div()
                            .id("prefs-scroll-wrapper")
                            .debug_selector(|| "prefs-scroll-wrapper".to_string())
                            .flex_1()
                            .min_h(px(0.0))
                            .min_w_0()
                            .flex()
                            .flex_row()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .id(SharedString::from(format!("prefs-content-{active_tab:?}")))
                                    .debug_selector(|| "prefs-content-panel".to_string())
                                    .flex_1()
                                    .min_w_0()
                                    .h_full()
                                    .overflow_y_scroll()
                                    .track_scroll(&scroll_handle)
                                    .child(div().w_full().flex_none().flex().flex_col().child(content)),
                            )
                            .child(
                                div()
                                    .id("prefs-scrollbar-lane")
                                    .debug_selector(|| "prefs-scrollbar-lane".to_string())
                                    .w(px(16.0))
                                    .h_full()
                                    .flex_shrink_0()
                                    .relative()
                                    .child(
                                        Scrollbar::vertical(&scroll_handle)
                                            .id(SharedString::from(format!("prefs-sb-{active_tab:?}")))
                                            .viewport_from_layout(),
                                    ),
                            ),
                    ),
            ),
        )
        .child(
            div()
                .w_full()
                .pt(px(8.0))
                .border_t_1()
                .border_color(border)
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_xs()
                        .text_color(if app.settings_failure.get() { color_to_hsla(p.error_fg) } else { muted })
                        .child(
                            cat.t(if app.settings_failure.get() {
                                "prefs.save_failed"
                            } else {
                                "prefs.restart_note"
                            })
                            .to_string(),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(primary_btn(
                            "prefs-ok-btn",
                            cat.t("common.ok").to_string(),
                            p,
                            cx,
                            Box::new(|a, _, cx| {
                                a.accept_preferences(cx);
                            }),
                        ))
                        .child(secondary_btn(
                            "prefs-cancel-btn",
                            cat.t("common.cancel").to_string(),
                            p,
                            cx,
                            Box::new(|a, _, cx| {
                                a.cancel_preferences(cx);
                            }),
                        )),
                ),
        )
}
