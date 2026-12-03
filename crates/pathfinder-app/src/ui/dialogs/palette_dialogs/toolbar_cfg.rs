use crate::state::{ActiveModal, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{primary_btn, secondary_btn};
use gpui_kit::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::{PathFinderPalette, ToolbarGroupsVisibility};

type ToggleFn = Box<dyn Fn(&mut PathFinderApp, &mut Context<PathFinderApp>)>;

fn tb_chk(
    id: &'static str,
    label: String,
    checked: bool,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
    on_toggle: ToggleFn,
) -> impl IntoElement + use<> {
    let fg = color_to_hsla(p.editor_fg);
    let accent = color_to_hsla(p.accent_blue);
    let border = color_to_hsla(p.border);
    let hover = color_to_hsla(p.list_hover_bg);

    div()
        .id(SharedString::from(id))
        .debug_selector(move || id.to_string())
        .px(px(8.0))
        .py(px(6.0))
        .rounded(px(4.0))
        .cursor_pointer()
        .flex()
        .items_center()
        .gap(px(8.0))
        .text_xs()
        .text_color(fg)
        .hover(move |s| s.bg(hover))
        .on_click(cx.listener(move |this, _, _, cx| on_toggle(this, cx)))
        .child(
            div()
                .w(px(15.0))
                .h(px(15.0))
                .rounded(px(3.0))
                .border_1()
                .border_color(if checked { accent } else { border })
                .bg(if checked {
                    accent
                } else {
                    gpui_kit::transparent_black()
                })
                .flex()
                .items_center()
                .justify_center()
                .text_color(color_to_hsla(p.accent_blue_fg))
                .child(if checked { "✓" } else { "" }),
        )
        .child(label)
}

pub(super) fn render_configure_toolbar(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let show = app.settings.show_toolbar;
    let g = app.settings.toolbar_groups.clone();

    (
        t("dialog.configure_toolbar_title"),
        440.0,
        div()
            .flex()
            .flex_col()
            .gap(px(6.0))
            .child(tb_chk(
                "tbcfg-show",
                t("menu.view.show_toolbar"),
                show,
                p,
                cx,
                Box::new(|a, cx| a.toggle_show_toolbar(cx)),
            ))
            .child(tb_chk(
                "tbcfg-sync",
                t("toolbar.group_sync"),
                g.sync,
                p,
                cx,
                Box::new(|a, cx| {
                    a.settings.toolbar_groups.sync = !a.settings.toolbar_groups.sync;
                    a.persist_settings();
                    cx.notify();
                }),
            ))
            .child(tb_chk(
                "tbcfg-commit",
                t("toolbar.group_commit"),
                g.commit,
                p,
                cx,
                Box::new(|a, cx| {
                    a.settings.toolbar_groups.commit = !a.settings.toolbar_groups.commit;
                    a.persist_settings();
                    cx.notify();
                }),
            ))
            .child(tb_chk(
                "tbcfg-stash",
                t("toolbar.group_stash"),
                g.stash,
                p,
                cx,
                Box::new(|a, cx| {
                    a.settings.toolbar_groups.stash = !a.settings.toolbar_groups.stash;
                    a.persist_settings();
                    cx.notify();
                }),
            ))
            .child(tb_chk(
                "tbcfg-inspect",
                t("toolbar.group_inspect"),
                g.inspect,
                p,
                cx,
                Box::new(|a, cx| {
                    a.settings.toolbar_groups.inspect = !a.settings.toolbar_groups.inspect;
                    a.persist_settings();
                    cx.notify();
                }),
            ))
            .child(tb_chk(
                "tbcfg-branch",
                t("toolbar.group_branch"),
                g.branch,
                p,
                cx,
                Box::new(|a, cx| {
                    a.settings.toolbar_groups.branch = !a.settings.toolbar_groups.branch;
                    a.persist_settings();
                    cx.notify();
                }),
            ))
            .child(
                div()
                    .mt(px(8.0))
                    .flex()
                    .justify_between()
                    .child(secondary_btn(
                        "tbcfg-reset",
                        t("common.reset"),
                        p,
                        cx,
                        Box::new(|a, _, cx| {
                            a.settings.show_toolbar = true;
                            a.settings.toolbar_groups = ToolbarGroupsVisibility::default();
                            a.persist_settings();
                            cx.notify();
                        }),
                    ))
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
