use crate::assets::AnyIcon;
use crate::assets::PathfinderIcon;
use crate::foundation::PathFinderPalette;
use crate::foundation::ToolbarButtonsVisibility;
use crate::foundation::ToolbarGroupsVisibility;
use crate::state::ActiveModal;
use crate::state::PathFinderApp;
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::primary_btn;
use crate::ui::widgets::secondary_btn;
use gpui_kit::AnyElement;
use gpui_kit::Context;
use gpui_kit::FontWeight;
use gpui_kit::InteractiveElement;
use gpui_kit::IntoElement;
use gpui_kit::ParentElement;
use gpui_kit::SharedString;
use gpui_kit::StatefulInteractiveElement;
use gpui_kit::Styled;
use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::div;
use gpui_kit::px;

type ToggleFn = Box<dyn Fn(&mut PathFinderApp, &mut Context<PathFinderApp>)>;

struct ButtonToggleSpec {
    id: &'static str,
    icon: AnyIcon,
    label: String,
    checked: bool,
    on_toggle: ToggleFn,
}

struct GroupCardSpec {
    id: &'static str,
    title: String,
    enabled: bool,
    master_on: bool,
    on_toggle_group: ToggleFn,
    items: Vec<ButtonToggleSpec>,
}

fn checkbox_box(checked: bool, muted_state: bool, p: &PathFinderPalette) -> impl IntoElement {
    let accent = color_to_hsla(p.accent_blue);
    let border = color_to_hsla(p.border);
    let fill = if checked {
        if muted_state { accent.opacity(0.45) } else { accent }
    } else {
        gpui_kit::transparent_black()
    };

    div()
        .w(px(14.0))
        .h(px(14.0))
        .flex_shrink_0()
        .rounded(px(3.0))
        .border_1()
        .border_color(if checked { fill } else { border })
        .bg(fill)
        .flex()
        .items_center()
        .justify_center()
        .text_xs()
        .text_color(color_to_hsla(p.accent_blue_fg))
        .child(if checked { "✓" } else { "" })
}

fn render_group_card(
    spec: GroupCardSpec,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let panel_bg = color_to_hsla(p.panel_bg);
    let hover = color_to_hsla(p.list_hover_bg);

    let total = spec.items.len();
    let active_count = if spec.enabled { spec.items.iter().filter(|it| it.checked).count() } else { 0 };
    let group_id = spec.id;
    let group_on = spec.enabled;
    let master_on = spec.master_on;
    let on_toggle_group = spec.on_toggle_group;

    let mut items_col = div().flex().flex_col().gap(px(1.0)).pt(px(3.0));
    for item in spec.items {
        let item_id = item.id;
        let item_on = item.checked;
        let dimmed = !master_on || !group_on;
        let on_toggle = item.on_toggle;
        items_col = items_col.child(
            div()
                .id(SharedString::from(item_id))
                .debug_selector(move || item_id.to_string())
                .px(px(6.0))
                .py(px(2.5))
                .rounded(px(4.0))
                .cursor_pointer()
                .flex()
                .items_center()
                .gap(px(7.0))
                .text_xs()
                .text_color(if dimmed { muted } else { fg })
                .hover(move |s| s.bg(hover))
                .on_click(cx.listener(move |this, _, _, cx| on_toggle(this, cx)))
                .child(checkbox_box(item_on, dimmed, p))
                .child(Icon::new(item.icon).size(px(12.0)).text_color(if dimmed || !item_on { muted } else { fg }))
                .child(item.label),
        );
    }

    div()
        .flex_1()
        .min_w(px(0.0))
        .p(px(7.0))
        .rounded(px(f32::from(p.panel_radius_px).max(4.0)))
        .bg(panel_bg)
        .border_1()
        .border_color(border)
        .flex()
        .flex_col()
        .child(
            div()
                .id(SharedString::from(group_id))
                .debug_selector(move || group_id.to_string())
                .px(px(4.0))
                .py(px(2.5))
                .rounded(px(4.0))
                .cursor_pointer()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(6.0))
                .hover(move |s| s.bg(hover))
                .on_click(cx.listener(move |this, _, _, cx| on_toggle_group(this, cx)))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(7.0))
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(if master_on { fg } else { muted })
                        .child(checkbox_box(group_on, !master_on, p))
                        .child(spec.title),
                )
                .child(div().text_xs().text_color(muted).child(format!("{active_count}/{total}"))),
        )
        .child(div().mt(px(3.0)).h(px(1.0)).w_full().bg(border))
        .child(items_col)
}

pub(crate) fn render(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let show = app.settings.show_toolbar;

    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let hover = color_to_hsla(p.list_hover_bg);

    (
        t("dialog.configure_toolbar_title"),
        640.0,
        div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .child(
                        div()
                            .id("tbcfg-show")
                            .debug_selector(|| "tbcfg-show".to_string())
                            .px(px(6.0))
                            .py(px(4.0))
                            .rounded(px(4.0))
                            .cursor_pointer()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(fg)
                            .hover(move |s| s.bg(hover))
                            .on_click(cx.listener(|this, _, _, cx| this.toggle_show_toolbar(cx)))
                            .child(checkbox_box(show, false, p))
                            .child(t("menu.view.show_toolbar")),
                    )
                    .child(div().text_xs().text_color(muted).child(t("toolbar.configure_hint"))),
            )
            .child(
                div().id("tbcfg-scroll-area").max_h(px(480.0)).w_full().overflow_y_scrollbar().child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(7.0))
                        .pr(px(12.0))
                        .child(
                            div()
                                .flex()
                                .gap(px(7.0))
                                .child(toolbar_local::sync(app, p, cx))
                                .child(toolbar_local::commit(app, p, cx)),
                        )
                        .child(
                            div()
                                .flex()
                                .gap(px(7.0))
                                .child(toolbar_local::stash(app, p, cx))
                                .child(toolbar_views::inspect(app, p, cx)),
                        )
                        .child(
                            div()
                                .flex()
                                .gap(px(7.0))
                                .child(toolbar_views::branch(app, p, cx))
                                .child(toolbar_views::persp(app, p, cx)),
                        ),
                ),
            )
            .child(
                div()
                    .mt(px(4.0))
                    .flex()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child(secondary_btn(
                                "tbcfg-reset",
                                t("common.reset"),
                                p,
                                cx,
                                Box::new(|a, _, cx| {
                                    a.settings.show_toolbar = true;
                                    a.settings.toolbar_groups = ToolbarGroupsVisibility::default();
                                    a.settings.toolbar_buttons = ToolbarButtonsVisibility::default();
                                    a.persist_settings();
                                    cx.notify();
                                }),
                            ))
                            .child(secondary_btn(
                                "tbcfg-compact",
                                t("toolbar.compact_preset"),
                                p,
                                cx,
                                Box::new(|a, _, cx| {
                                    a.settings.show_toolbar = true;
                                    a.settings.toolbar_groups = ToolbarGroupsVisibility::default();
                                    a.settings.toolbar_buttons = ToolbarButtonsVisibility::compact_preset();
                                    a.persist_settings();
                                    cx.notify();
                                }),
                            )),
                    )
                    .child(primary_btn(
                        "tbcfg-ok",
                        t("common.close"),
                        p,
                        cx,
                        Box::new(|a, _, cx| {
                            a.modal = ActiveModal::None;
                            cx.notify();
                        }),
                    )),
            )
            .into_any_element(),
    )
}

mod toolbar_local;
mod toolbar_views;

mod toolbar_controls;
use toolbar_controls::btn_toggle;
use toolbar_controls::group_toggle;
