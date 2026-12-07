//! `Git Config` preferences page with global Git configuration editor and config file paths.

use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::dialogs::user_git_config::render_global_config_panel;
use gpui_kit::AnyElement;
use gpui_kit::Context;
use gpui_kit::IntoElement;
use gpui_kit::ParentElement;
use gpui_kit::Styled;
use gpui_kit::div;
use gpui_kit::px;
use pathfinder_core::PathFinderPalette;

pub(super) fn render(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> AnyElement {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let muted = color_to_hsla(p.muted_fg);
    let fg = color_to_hsla(p.editor_fg);
    let border = color_to_hsla(p.border);
    let box_bg = color_to_hsla(p.sidebar_bg);

    let user_cfg = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(|h| {
            std::path::PathBuf::from(h)
                .join(".gitconfig")
                .display()
                .to_string()
        })
        .unwrap_or_else(|| "~/.gitconfig".to_string());
    let sys_cfg = if cfg!(windows) {
        "C:\\Program Files\\Git\\etc\\gitconfig".to_string()
    } else {
        "/etc/gitconfig".to_string()
    };

    let path_row = |label: String, val: String| {
        div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .text_xs()
            .child(div().w(px(130.0)).text_color(muted).child(label))
            .child(
                div()
                    .flex_1()
                    .px(px(6.0))
                    .py(px(3.0))
                    .rounded(px(3.0))
                    .bg(box_bg)
                    .border_1()
                    .border_color(border)
                    .font_family("Consolas")
                    .text_color(fg)
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .child(val),
            )
    };

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(render_global_config_panel(
            app,
            &app.global_config_entries,
            p,
            false,
            cx,
        ))
        .child(div().h(px(1.0)).w_full().bg(border))
        .child(path_row(t("prefs.config_user_file"), user_cfg))
        .child(path_row(t("prefs.config_system_file"), sys_cfg))
        .into_any_element()
}
