use super::*;

pub(super) fn sync(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let t = |k: &str| app.catalog.t(k).to_string();
    let show = app.settings.show_toolbar;
    let g = &app.settings.toolbar_groups;
    let b = &app.settings.toolbar_buttons;
    let g_sync: fn(&mut ToolbarGroupsVisibility) -> &mut bool = |x| &mut x.sync;
    render_group_card(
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
    )
}
pub(super) fn commit(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let t = |k: &str| app.catalog.t(k).to_string();
    let show = app.settings.show_toolbar;
    let g = &app.settings.toolbar_groups;
    let b = &app.settings.toolbar_buttons;
    let g_commit: fn(&mut ToolbarGroupsVisibility) -> &mut bool = |x| &mut x.commit;
    render_group_card(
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
    )
}
pub(super) fn stash(
    app: &PathFinderApp,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let t = |k: &str| app.catalog.t(k).to_string();
    let show = app.settings.show_toolbar;
    let g = &app.settings.toolbar_groups;
    let b = &app.settings.toolbar_buttons;
    let g_stash: fn(&mut ToolbarGroupsVisibility) -> &mut bool = |x| &mut x.stash;
    render_group_card(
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
    )
}
