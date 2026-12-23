use super::*;

pub(super) fn buttons_row(
    mut row: gpui_kit::Div,
    app: &PathFinderApp,
    p: &PathFinderPalette,
    c: &ToolbarColors,
    has_repo: bool,
    cx: &mut Context<PathFinderApp>,
) -> gpui_kit::Div {
    let buttons = &app.settings.toolbar_buttons;
    let t = |k: &str| app.catalog.t(k).to_string();
    if app.settings.toolbar_groups.stash {
        let any_stash = buttons.save_stash || buttons.apply_stash;
        if buttons.save_stash {
            row = row.child(render_toolbar_btn(
                app,
                p,
                ToolbarButtonSpec {
                    id: "stash",
                    icon: AnyIcon::Pf(PathfinderIcon::Stash),
                    label: t("toolbar.stash"),
                    tint: c.accent,
                    enabled: has_repo,
                    active: false,
                    dropdown: Some(ToolbarDropdown::SaveStash),
                    dropdown_only: false,
                },
                c,
                Box::new(|a, w, cx| {
                    a.open_modal(
                        ActiveModal::SaveStash {
                            include_untracked: true,
                            keep_index: false,
                            selected_only: false,
                        },
                        &[],
                        w,
                        cx,
                    );
                }),
                cx,
            ));
        }
        if buttons.apply_stash {
            row = row.child(render_toolbar_btn(
                app,
                p,
                ToolbarButtonSpec {
                    id: "apply-stash",
                    icon: AnyIcon::Kit(IconName::ArchiveRestore),
                    label: t("toolbar.apply_stash"),
                    tint: c.warn_fg,
                    enabled: has_repo,
                    active: false,
                    dropdown: Some(ToolbarDropdown::ApplyStash),
                    dropdown_only: false,
                },
                c,
                Box::new(|a, _, cx| a.apply_latest_stash(cx)),
                cx,
            ));
        }
        if any_stash {
            row = row.child(cluster_gap());
        }
    }

    row
}
