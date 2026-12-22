//! Detailed `Configure Toolbar...` dialog with per-group and per-button visibility controls.

use crate::assets::AnyIcon;
use crate::assets::PathfinderIcon;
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
use pathfinder_core::PathFinderPalette;
use pathfinder_core::ToolbarButtonsVisibility;
use pathfinder_core::ToolbarGroupsVisibility;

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
        if muted_state {
            accent.opacity(0.45)
        } else {
            accent
        }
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

fn btn_toggle(
    id: &'static str,
    icon: AnyIcon,
    label: String,
    checked: bool,
    group_mut: fn(&mut ToolbarGroupsVisibility) -> &mut bool,
    btn_mut: fn(&mut ToolbarButtonsVisibility) -> &mut bool,
) -> ButtonToggleSpec {
    ButtonToggleSpec {
        id,
        icon,
        label,
        checked,
        on_toggle: Box::new(move |a, cx| {
            let slot = btn_mut(&mut a.settings.toolbar_buttons);
            *slot = !*slot;
            if *slot {
                *group_mut(&mut a.settings.toolbar_groups) = true;
            }
            a.persist_settings();
            cx.notify();
        }),
    }
}

fn group_toggle(group_mut: fn(&mut ToolbarGroupsVisibility) -> &mut bool) -> ToggleFn {
    Box::new(move |a, cx| {
        let slot = group_mut(&mut a.settings.toolbar_groups);
        *slot = !*slot;
        a.persist_settings();
        cx.notify();
    })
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
    let active_count = if spec.enabled {
        spec.items.iter().filter(|it| it.checked).count()
    } else {
        0
    };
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
                .child(
                    Icon::new(item.icon)
                        .size(px(12.0))
                        .text_color(if dimmed || !item_on { muted } else { fg }),
                )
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
                .child(
                    div()
                        .text_xs()
                        .text_color(muted)
                        .child(format!("{active_count}/{total}")),
                ),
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
    let g = app.settings.toolbar_groups.clone();
    let b = app.settings.toolbar_buttons.clone();

    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let hover = color_to_hsla(p.list_hover_bg);

    type GroupMut = fn(&mut ToolbarGroupsVisibility) -> &mut bool;
    let g_sync: GroupMut = |x| &mut x.sync;
    let g_commit: GroupMut = |x| &mut x.commit;
    let g_stash: GroupMut = |x| &mut x.stash;
    let g_inspect: GroupMut = |x| &mut x.inspect;
    let g_branch: GroupMut = |x| &mut x.branch;
    let g_persp: GroupMut = |x| &mut x.perspectives;

    let sync_card = render_group_card(
        GroupCardSpec {
            id: "tbcfg-sync",
            title: t("toolbar.group_sync"),
            enabled: g.sync,
            master_on: show,
            on_toggle_group: group_toggle(g_sync),
            items: vec![
                btn_toggle(
                    "tbcfg-btn-pull",
                    AnyIcon::Pf(PathfinderIcon::Pull),
                    t("toolbar.pull"),
                    b.pull,
                    g_sync,
                    |x| &mut x.pull,
                ),
                btn_toggle(
                    "tbcfg-btn-sync",
                    AnyIcon::Pf(PathfinderIcon::Fetch),
                    t("toolbar.sync"),
                    b.sync,
                    g_sync,
                    |x| &mut x.sync,
                ),
                btn_toggle(
                    "tbcfg-btn-push",
                    AnyIcon::Pf(PathfinderIcon::Push),
                    t("toolbar.push"),
                    b.push,
                    g_sync,
                    |x| &mut x.push,
                ),
            ],
        },
        p,
        cx,
    );

    let commit_card = render_group_card(
        GroupCardSpec {
            id: "tbcfg-commit",
            title: t("toolbar.group_commit"),
            enabled: g.commit,
            master_on: show,
            on_toggle_group: group_toggle(g_commit),
            items: vec![
                btn_toggle(
                    "tbcfg-btn-commit",
                    AnyIcon::Pf(PathfinderIcon::FileCheck),
                    t("commit.button"),
                    b.commit,
                    g_commit,
                    |x| &mut x.commit,
                ),
                btn_toggle(
                    "tbcfg-btn-stage",
                    AnyIcon::Pf(PathfinderIcon::Plus),
                    t("toolbar.stage"),
                    b.stage,
                    g_commit,
                    |x| &mut x.stage,
                ),
                btn_toggle(
                    "tbcfg-btn-index-editor",
                    AnyIcon::Pf(PathfinderIcon::CodeFile),
                    t("toolbar.index_editor"),
                    b.index_editor,
                    g_commit,
                    |x| &mut x.index_editor,
                ),
                btn_toggle(
                    "tbcfg-btn-unstage",
                    AnyIcon::Kit(IconName::Minus),
                    t("toolbar.unstage"),
                    b.unstage,
                    g_commit,
                    |x| &mut x.unstage,
                ),
                btn_toggle(
                    "tbcfg-btn-discard",
                    AnyIcon::Pf(PathfinderIcon::Discard),
                    t("toolbar.discard"),
                    b.discard,
                    g_commit,
                    |x| &mut x.discard,
                ),
            ],
        },
        p,
        cx,
    );

    let stash_card = render_group_card(
        GroupCardSpec {
            id: "tbcfg-stash",
            title: t("toolbar.group_stash"),
            enabled: g.stash,
            master_on: show,
            on_toggle_group: group_toggle(g_stash),
            items: vec![
                btn_toggle(
                    "tbcfg-btn-save-stash",
                    AnyIcon::Pf(PathfinderIcon::Stash),
                    t("toolbar.stash"),
                    b.save_stash,
                    g_stash,
                    |x| &mut x.save_stash,
                ),
                btn_toggle(
                    "tbcfg-btn-apply-stash",
                    AnyIcon::Kit(IconName::ArchiveRestore),
                    t("toolbar.apply_stash"),
                    b.apply_stash,
                    g_stash,
                    |x| &mut x.apply_stash,
                ),
            ],
        },
        p,
        cx,
    );

    let inspect_card = render_group_card(
        GroupCardSpec {
            id: "tbcfg-inspect",
            title: t("toolbar.group_inspect"),
            enabled: g.inspect,
            master_on: show,
            on_toggle_group: group_toggle(g_inspect),
            items: vec![
                btn_toggle(
                    "tbcfg-btn-log",
                    AnyIcon::Pf(PathfinderIcon::Branch),
                    t("toolbar.log"),
                    b.log,
                    g_inspect,
                    |x| &mut x.log,
                ),
                btn_toggle(
                    "tbcfg-btn-blame",
                    AnyIcon::Kit(IconName::Eye),
                    t("toolbar.blame"),
                    b.blame,
                    g_inspect,
                    |x| &mut x.blame,
                ),
                btn_toggle(
                    "tbcfg-btn-investigate",
                    AnyIcon::Pf(PathfinderIcon::Search),
                    t("toolbar.grep"),
                    b.investigate,
                    g_inspect,
                    |x| &mut x.investigate,
                ),
                btn_toggle(
                    "tbcfg-btn-conflicts",
                    AnyIcon::Pf(PathfinderIcon::Warning),
                    t("toolbar.conflicts"),
                    b.conflicts,
                    g_inspect,
                    |x| &mut x.conflicts,
                ),
            ],
        },
        p,
        cx,
    );

    let branch_card = render_group_card(
        GroupCardSpec {
            id: "tbcfg-branch",
            title: t("toolbar.group_branch"),
            enabled: g.branch,
            master_on: show,
            on_toggle_group: group_toggle(g_branch),
            items: vec![
                btn_toggle(
                    "tbcfg-btn-git-flow",
                    AnyIcon::Pf(PathfinderIcon::GitFork),
                    t("menu.branch.git_flow"),
                    b.git_flow,
                    g_branch,
                    |x| &mut x.git_flow,
                ),
                btn_toggle(
                    "tbcfg-btn-branch",
                    AnyIcon::Pf(PathfinderIcon::Branch),
                    t("toolbar.branch"),
                    b.branch,
                    g_branch,
                    |x| &mut x.branch,
                ),
                btn_toggle(
                    "tbcfg-btn-merge",
                    AnyIcon::Pf(PathfinderIcon::Merge),
                    t("toolbar.merge"),
                    b.merge,
                    g_branch,
                    |x| &mut x.merge,
                ),
                btn_toggle(
                    "tbcfg-btn-rebase",
                    AnyIcon::Pf(PathfinderIcon::Rebase),
                    t("toolbar.rebase"),
                    b.rebase,
                    g_branch,
                    |x| &mut x.rebase,
                ),
                btn_toggle(
                    "tbcfg-btn-refresh",
                    AnyIcon::Kit(IconName::RefreshCw),
                    t("toolbar.refresh"),
                    b.refresh,
                    g_branch,
                    |x| &mut x.refresh,
                ),
            ],
        },
        p,
        cx,
    );

    let persp_card = render_group_card(
        GroupCardSpec {
            id: "tbcfg-perspectives",
            title: t("toolbar.group_perspectives"),
            enabled: g.perspectives,
            master_on: show,
            on_toggle_group: group_toggle(g_persp),
            items: vec![
                btn_toggle(
                    "tbcfg-btn-working-tree",
                    AnyIcon::Pf(PathfinderIcon::Folder),
                    t("perspective.working_tree"),
                    b.working_tree,
                    g_persp,
                    |x| &mut x.working_tree,
                ),
                btn_toggle(
                    "tbcfg-btn-review",
                    AnyIcon::Pf(PathfinderIcon::GitPullRequest),
                    t("perspective.review"),
                    b.review,
                    g_persp,
                    |x| &mut x.review,
                ),
                btn_toggle(
                    "tbcfg-btn-workflow",
                    AnyIcon::Pf(PathfinderIcon::GitFork),
                    t("perspective.workflow"),
                    b.workflow,
                    g_persp,
                    |x| &mut x.workflow,
                ),
                btn_toggle(
                    "tbcfg-btn-log-graph",
                    AnyIcon::Pf(PathfinderIcon::Branch),
                    t("perspective.log_graph"),
                    b.log_graph,
                    g_persp,
                    |x| &mut x.log_graph,
                ),
            ],
        },
        p,
        cx,
    );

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
                    .child(
                        div()
                            .text_xs()
                            .text_color(muted)
                            .child(t("toolbar.configure_hint")),
                    ),
            )
            .child(
                div()
                    .id("tbcfg-scroll-area")
                    .max_h(px(480.0))
                    .w_full()
                    .overflow_y_scrollbar()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(7.0))
                            .pr(px(12.0))
                            .child(
                                div()
                                    .flex()
                                    .gap(px(7.0))
                                    .child(sync_card)
                                    .child(commit_card),
                            )
                            .child(
                                div()
                                    .flex()
                                    .gap(px(7.0))
                                    .child(stash_card)
                                    .child(inspect_card),
                            )
                            .child(
                                div()
                                    .flex()
                                    .gap(px(7.0))
                                    .child(branch_card)
                                    .child(persp_card),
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
                                    a.settings.toolbar_buttons =
                                        ToolbarButtonsVisibility::default();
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
                                    a.settings.toolbar_buttons =
                                        ToolbarButtonsVisibility::compact_preset();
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
