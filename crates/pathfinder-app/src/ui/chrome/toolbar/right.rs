use super::buttons::ToolbarColors;
use crate::state::{ActiveSpecialView, PathFinderApp, PrefsTab};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::icon_sm;
use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px, rems,
};
use pathfinder_core::{Catalog, PathFinderPalette, Perspective};

pub(super) fn render_right_controls(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cat: &Catalog,
    c: &ToolbarColors,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let accent = c.accent;
    let accent_fg = c.accent_fg;
    let fg = c.fg;
    let muted = c.muted;
    let hover = c.hover;

    let persp_btn = |persp: Perspective, icon: IconName| {
        let active = app.perspective == persp
            && (app.detail_windows.enabled
                || app
                    .active_tab()
                    .is_none_or(|tab| matches!(tab.special_view, ActiveSpecialView::None)));
        let lbl = cat.t(persp.i18n_key()).to_string();
        div()
            .id(SharedString::from(format!("persp-{:?}", persp)))
            .debug_selector(move || format!("persp-{:?}", persp))
            .px(rems(0.375))
            .py(rems(0.25))
            .rounded(px(3.0))
            .flex()
            .items_center()
            .gap(rems(0.1875))
            .cursor_pointer()
            .text_xs()
            .whitespace_nowrap()
            .font_weight(if active {
                gpui_kit::FontWeight::SEMIBOLD
            } else {
                gpui_kit::FontWeight::NORMAL
            })
            .bg(if active {
                accent
            } else {
                gpui_kit::transparent_black()
            })
            .text_color(if active { accent_fg } else { fg })
            .hover(move |s| if active { s.bg(accent) } else { s.bg(hover) })
            .on_click(cx.listener(move |this, _, _, cx| this.set_perspective(persp, cx)))
            .child(Icon::new(icon).size(rems(0.75)).text_color(if active {
                accent_fg
            } else {
                muted
            }))
            .child(lbl)
    };

    div()
        .flex()
        .items_center()
        .gap(px(6.0))
        .child(
            div()
                .flex()
                .items_center()
                .p(px(2.0))
                .rounded(px(5.0))
                .bg(color_to_hsla(p.editor_bg))
                .border_1()
                .border_color(c.border)
                .child(persp_btn(Perspective::WorkingTree, IconName::FolderOpen))
                .child(persp_btn(Perspective::Review, IconName::GitCompareArrows))
                .child(persp_btn(Perspective::Workflow, IconName::GitBranch))
                .child(persp_btn(Perspective::LogGraph, IconName::GitGraph)),
        )
        .child(
            div()
                .id("tb-prefs")
                .p(rems(0.375))
                .rounded(px(4.0))
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .on_click(cx.listener(|this, _, w, cx| {
                    this.open_preferences_modal(PrefsTab::Appearance, w, cx);
                }))
                .child(icon_sm(IconName::Settings, fg)),
        )
}
