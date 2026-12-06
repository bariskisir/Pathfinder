mod appearance;
mod appearance_scale;
mod appearance_theme;
mod controls;
mod diff_tab;
mod git_pull_push;
mod git_tab;
mod low_level;
mod low_level_props;
mod tools_tab;
mod updates_shortcuts;
mod workspace_filters;
mod workspace_tab;

use crate::state::{ActiveModal, PathFinderApp, PrefsTab};
use crate::theme_bridge::color_to_hsla;
use crate::ui::dialogs::palette_dialogs::render_global_config_panel;
use gpui_kit::component::scroll::Scrollbar;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, point, px,
};
use pathfinder_core::PathFinderPalette;

pub fn render(
    app: &mut PathFinderApp,
    active_tab: PrefsTab,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();

    let fg = color_to_hsla(p.editor_fg);
    let border = color_to_hsla(p.border);
    let accent = color_to_hsla(p.accent_blue);
    let accent_fg = color_to_hsla(p.accent_blue_fg);

    let tabs = [
        (PrefsTab::Appearance, t("prefs.tab_appearance")),
        (PrefsTab::Git, t("prefs.tab_git")),
        (PrefsTab::GitConfig, t("prefs.tab_git_config")),
        (PrefsTab::Diff, t("prefs.tab_diff")),
        (PrefsTab::Workspace, t("prefs.tab_workspace")),
        (PrefsTab::Updates, t("prefs.tab_updates")),
        (PrefsTab::ExternalTools, t("prefs.tab_tools")),
        (PrefsTab::Shortcuts, t("prefs.tab_shortcuts")),
        (PrefsTab::LowLevel, t("prefs.tab_low_level")),
    ];

    let mut nav = div()
        .w(px(180.0))
        .pr(px(10.0))
        .border_r_1()
        .border_color(border)
        .flex()
        .flex_col()
        .gap(px(4.0));

    for (tab_kind, label) in tabs {
        let on = tab_kind == active_tab;
        let tab_id = format!("ptab-{:?}", tab_kind);
        let tab_dbg = tab_id.clone();
        nav = nav.child(
            div()
                .id(SharedString::from(tab_id))
                .debug_selector(move || tab_dbg.clone())
                .px(px(8.0))
                .py(px(6.0))
                .rounded(px(4.0))
                .cursor_pointer()
                .text_xs()
                .bg(if on {
                    accent
                } else {
                    gpui_kit::transparent_black()
                })
                .text_color(if on { accent_fg } else { fg })
                .on_click(cx.listener(move |this, _, w, cx| {
                    this.prefs_scroll_handle.set_offset(point(px(0.0), px(0.0)));
                    if tab_kind == PrefsTab::GitConfig {
                        this.open_user_git_config_modal(true, w, cx);
                    } else {
                        this.modal = ActiveModal::Preferences(tab_kind);
                        cx.notify();
                    }
                }))
                .child(label),
        );
    }

    let content: gpui_kit::AnyElement = match active_tab {
        PrefsTab::Appearance => appearance::render(app, p, cx),
        PrefsTab::Git => git_tab::render(app, p, cx),
        PrefsTab::GitConfig => {
            render_global_config_panel(app, &app.global_config_entries, p, false, cx)
        }
        PrefsTab::Diff => diff_tab::render(app, p, cx),
        PrefsTab::Workspace => workspace_tab::render(app, p, cx),
        PrefsTab::Updates => updates_shortcuts::render_updates(app, p, cx),
        PrefsTab::ExternalTools => tools_tab::render(app, p, cx),
        PrefsTab::Shortcuts => updates_shortcuts::render_shortcuts(p),
        PrefsTab::LowLevel => low_level::render(app, p, cx),
    };

    let scroll_handle = app.prefs_scroll_handle.clone();

    div()
        .w_full()
        .h(px(440.0))
        .flex()
        .gap(px(14.0))
        .child(nav)
        .child(
            div()
                .id("prefs-scroll-wrapper")
                .debug_selector(|| "prefs-scroll-wrapper".to_string())
                .flex_1()
                .min_w_0()
                .h_full()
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
        )
}
