use super::about_helpers::{link_card, render_header, sys_cell};
use crate::state::{ActiveModal, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::primary_btn;
use gpui_kit::{Context, IntoElement, ParentElement, Styled, div, px};
use pathfinder_core::{
    APP_VERSION, AUTHOR_NAME, AUTHOR_URL, ISSUES_URL, PathFinderPalette, RELEASES_URL, REPO_URL,
};

pub(super) fn render(
    app: &mut PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let muted = color_to_hsla(p.muted_fg);

    let platform_name = match pathfinder_core::current_platform() {
        pathfinder_core::PlatformKind::Windows => "Windows",
        pathfinder_core::PlatformKind::MacOs => "macOS",
        pathfinder_core::PlatformKind::Linux => "Linux",
    };
    let lang_val = format!(
        "{} ({})",
        app.catalog.active_display_name(),
        app.catalog.active_code()
    );

    (
        t("dialog.about_title"),
        560.0,
        div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(render_header(p, &cat))
            // Clickable external links (Author, Repository, Releases, Report Issue)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .text_xs()
                            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                            .text_color(muted)
                            .child(t("about.resources")),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(px(8.0))
                            .child(div().flex_1().child(link_card(
                                "abt-link-repo",
                                t("about.source_code"),
                                "github.com/bariskisir/pathfinder".to_string(),
                                REPO_URL,
                                p,
                                cx,
                            )))
                            .child(div().flex_1().child(link_card(
                                "abt-link-author",
                                t("about.author"),
                                AUTHOR_NAME.to_string(),
                                AUTHOR_URL,
                                p,
                                cx,
                            ))),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(px(8.0))
                            .child(div().flex_1().child(link_card(
                                "abt-link-releases",
                                t("about.releases"),
                                "GitHub Releases".to_string(),
                                RELEASES_URL,
                                p,
                                cx,
                            )))
                            .child(div().flex_1().child(link_card(
                                "abt-link-issues",
                                t("about.report_issue"),
                                "GitHub Issues".to_string(),
                                ISSUES_URL,
                                p,
                                cx,
                            ))),
                    ),
            )
            // System Information grid
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .text_xs()
                            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                            .text_color(muted)
                            .child(t("about.system_info")),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(px(6.0))
                            .child(sys_cell(t("about.version"), format!("v{APP_VERSION}"), p))
                            .child(sys_cell(t("about.platform"), platform_name.to_string(), p))
                            .child(sys_cell(t("about.license"), "MIT".to_string(), p)),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(px(6.0))
                            .child(sys_cell(t("about.git_version"), app.git_version.clone(), p))
                            .child(sys_cell(t("about.language"), lang_val, p)),
                    )
                    .child(sys_cell(
                        t("about.git_path"),
                        app.runner.git_executable().display().to_string(),
                        p,
                    )),
            )
            .child(div().mt(px(4.0)).flex().justify_end().child(primary_btn(
                "m-abt-ok",
                t("common.close"),
                p,
                cx,
                Box::new(|a, _, cx| {
                    a.modal = ActiveModal::None;
                    cx.notify();
                }),
            )))
            .into_any_element(),
    )
}
