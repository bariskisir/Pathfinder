use super::buttons::{ToolbarColors, tb_btn, tb_btn_inner, vsep};
use crate::state::{ActiveModal, PathFinderApp};
use gpui_kit::assets::IconName;
use gpui_kit::{Context, IntoElement, ParentElement, Styled, div, px};
use pathfinder_core::{Catalog, ToolbarGroupsVisibility};
use pathfinder_git::MergeMode;

#[allow(clippy::too_many_arguments)]
pub(super) fn render_secondary_groups(
    cat: &Catalog,
    c: &ToolbarColors,
    groups: &ToolbarGroupsVisibility,
    has_repo: bool,
    conflicts: usize,
    blame_active: bool,
    conflicts_active: bool,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let t = |k: &str| cat.t(k).to_string();
    let mut row = div().flex().items_center().gap(px(1.0));

    if groups.stash {
        row = row
            .child(tb_btn(
                "stash",
                IconName::Archive,
                t("toolbar.stash"),
                c.warn_fg,
                has_repo,
                c,
                Box::new(|a, w, cx| {
                    a.open_modal_with_defaults(
                        ActiveModal::SaveStash {
                            include_untracked: true,
                            keep_index: false,
                            selected_only: false,
                        },
                        ("Stash message", ""),
                        ("", ""),
                        ("", ""),
                        w,
                        cx,
                    );
                }),
                cx,
            ))
            .child(tb_btn(
                "apply-stash",
                IconName::ArchiveRestore,
                t("toolbar.apply_stash"),
                c.warn_fg,
                has_repo,
                c,
                Box::new(|a, _, cx| a.apply_latest_stash(cx)),
                cx,
            ))
            .child(vsep(c.border));
    }

    if groups.inspect {
        row = row
            .child(tb_btn_inner(
                "blame",
                IconName::Eye,
                t("toolbar.blame"),
                c.fg,
                has_repo,
                blame_active,
                c,
                Box::new(|a, _, cx| a.toggle_blame_view(cx)),
                cx,
            ))
            .child(tb_btn_inner(
                "conflicts",
                IconName::GitMergeConflict,
                if conflicts > 0 {
                    t("toolbar.resolve")
                } else {
                    t("toolbar.conflicts")
                },
                if conflicts > 0 { c.conflict_fg } else { c.fg },
                has_repo,
                conflicts_active,
                c,
                Box::new(|a, _, cx| a.toggle_conflict_solver_view(cx)),
                cx,
            ))
            .child(vsep(c.border));
    }

    if groups.branch {
        row = row
            .child(tb_btn(
                "branch",
                IconName::GitBranchPlus,
                t("toolbar.branch"),
                c.accent,
                has_repo,
                c,
                Box::new(|a, w, cx| {
                    a.open_modal_with_defaults(
                        ActiveModal::CreateBranch,
                        ("Branch name", ""),
                        ("Start point", "HEAD"),
                        ("", ""),
                        w,
                        cx,
                    );
                }),
                cx,
            ))
            .child(tb_btn(
                "merge",
                IconName::GitMerge,
                t("toolbar.merge"),
                c.info_fg,
                has_repo,
                c,
                Box::new(|a, w, cx| {
                    a.open_modal_with_defaults(
                        ActiveModal::MergeBranch {
                            mode: MergeMode::Default,
                            no_commit: false,
                        },
                        ("Branch to merge", ""),
                        ("", ""),
                        ("", ""),
                        w,
                        cx,
                    );
                }),
                cx,
            ))
            .child(tb_btn(
                "rebase",
                IconName::GitCompareArrows,
                t("toolbar.rebase"),
                c.fg,
                has_repo,
                c,
                Box::new(|a, w, cx| {
                    a.open_modal_with_defaults(
                        ActiveModal::RebaseBranch {
                            autostash: true,
                            rebase_merges: false,
                        },
                        ("Target ref", "main"),
                        ("Upstream (optional)", ""),
                        ("", ""),
                        w,
                        cx,
                    );
                }),
                cx,
            ))
            .child(vsep(c.border));
    }

    row.child(tb_btn(
        "refresh",
        IconName::RefreshCw,
        t("toolbar.refresh"),
        c.fg,
        has_repo,
        c,
        Box::new(|a, _, cx| a.refresh_active_repo(cx)),
        cx,
    ))
}
