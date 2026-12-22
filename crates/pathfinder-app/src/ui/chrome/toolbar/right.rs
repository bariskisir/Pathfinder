//! Right-aligned vertical icon-above-label perspective switcher and Preferences shortcut.

use super::buttons::ToolbarColors;
use crate::assets::AnyIcon;
use crate::assets::PathfinderIcon;
use crate::state::ActiveSpecialView;
use crate::state::PathFinderApp;
use crate::state::PrefsTab;
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::pf_icon;
use gpui_kit::Context;
use gpui_kit::FontWeight;
use gpui_kit::InteractiveElement;
use gpui_kit::IntoElement;
use gpui_kit::ParentElement;
use gpui_kit::SharedString;
use gpui_kit::StatefulInteractiveElement;
use gpui_kit::Styled;
use gpui_kit::component::Icon;
use gpui_kit::div;
use gpui_kit::px;
use gpui_kit::rems;
use pathfinder_core::Catalog;
use pathfinder_core::PathFinderPalette;
use pathfinder_core::Perspective;

pub(super) fn render_right_controls(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cat: &Catalog,
    c: &ToolbarColors,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let accent = c.accent;
    let accent_hover = c.accent_hover;
    let accent_fg = c.accent_fg;
    let fg = c.fg;
    let muted = c.muted;
    let hover = c.hover;
    let groups = &app.settings.toolbar_groups;
    let buttons = &app.settings.toolbar_buttons;

    let control_radius = px(f32::from(p.control_radius_px));
    let persp_btn = |persp: Perspective, icon: AnyIcon| {
        let active = app.perspective == persp
            && (app.detail_windows.enabled
                || app
                    .active_tab()
                    .is_none_or(|tab| matches!(tab.special_view, ActiveSpecialView::None)));
        let lbl = cat.t(persp.i18n_key()).to_string();
        div()
            .id(SharedString::from(format!("persp-{persp:?}")))
            .debug_selector(move || format!("persp-{persp:?}"))
            .min_w(rems(2.5))
            .h(rems(2.625))
            .px(rems(0.3125))
            .py(rems(0.125))
            .rounded(control_radius)
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(rems(0.15))
            .flex_shrink_0()
            .cursor_pointer()
            .bg(if active {
                accent
            } else {
                gpui_kit::transparent_black()
            })
            .text_color(if active { accent_fg } else { fg })
            .hover(move |s| {
                if active {
                    s.bg(accent_hover)
                } else {
                    s.bg(hover)
                }
            })
            .on_click(cx.listener(move |this, _, _, cx| this.set_perspective(persp, cx)))
            .child(Icon::new(icon).size(rems(0.95)).text_color(if active {
                accent_fg
            } else {
                muted
            }))
            .child(
                div()
                    .text_size(rems(0.625))
                    .whitespace_nowrap()
                    .font_weight(if active {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::NORMAL
                    })
                    .child(lbl),
            )
    };

    let any_persp = groups.perspectives
        && (buttons.working_tree || buttons.review || buttons.workflow || buttons.log_graph);

    let mut container = div().flex().items_center().flex_shrink_0().gap(px(5.0));

    if any_persp {
        let mut strip = div()
            .flex()
            .items_center()
            .gap(px(1.0))
            .p(px(2.0))
            .rounded(control_radius)
            .bg(color_to_hsla(p.editor_bg))
            .border_1()
            .border_color(c.border);
        if buttons.working_tree {
            strip = strip.child(persp_btn(
                Perspective::WorkingTree,
                AnyIcon::Pf(PathfinderIcon::Folder),
            ));
        }
        if buttons.review {
            strip = strip.child(persp_btn(
                Perspective::Review,
                AnyIcon::Pf(PathfinderIcon::GitPullRequest),
            ));
        }
        if buttons.workflow {
            strip = strip.child(persp_btn(
                Perspective::Workflow,
                AnyIcon::Pf(PathfinderIcon::GitFork),
            ));
        }
        if buttons.log_graph {
            strip = strip.child(persp_btn(
                Perspective::LogGraph,
                AnyIcon::Pf(PathfinderIcon::Branch),
            ));
        }
        container = container.child(strip);
    }

    container.child(
        div()
            .id("tb-prefs")
            .h(rems(2.625))
            .px(rems(0.375))
            .rounded(control_radius)
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .hover(move |s| s.bg(hover))
            .on_click(cx.listener(|this, _, w, cx| {
                this.open_preferences_modal(PrefsTab::Appearance, w, cx);
            }))
            .child(pf_icon(PathfinderIcon::Settings, 15.0, fg)),
    )
}
