use super::buttons::{ToolbarColors, tb_btn, tb_btn_inner, vsep};
use crate::state::{ActiveModal, PathFinderApp};
use gpui_kit::assets::IconName;
use gpui_kit::{Context, IntoElement, ParentElement, Styled, div, px};
use pathfinder_core::{Catalog, ToolbarGroupsVisibility};

pub(super) fn render_primary_groups(
    cat: &Catalog,
    c: &ToolbarColors,
    groups: &ToolbarGroupsVisibility,
    has_repo: bool,
    index_editor_active: bool,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let t = |k: &str| cat.t(k).to_string();
    let mut row = div().flex().items_center().gap(px(1.0));

    if groups.sync {
        row = row
            .child(tb_btn(
                "pull",
                IconName::ArrowDown,
                t("toolbar.pull"),
                c.accent,
                has_repo,
                c,
                Box::new(|a, w, cx| {
                    let (rem, br) = a
                        .active_tab()
                        .map(|tab| {
                            if tab.status.branch.upstream.is_some() {
                                (String::new(), String::new())
                            } else {
                                let r = tab
                                    .remotes
                                    .iter()
                                    .find(|r| r.name == "origin")
                                    .or_else(|| tab.remotes.first())
                                    .map(|r| r.name.clone())
                                    .unwrap_or_default();
                                let b = tab.status.branch.head_name.clone().unwrap_or_default();
                                (r, b)
                            }
                        })
                        .unwrap_or_default();
                    let mode = a.default_pull_mode();
                    let autostash = a.settings.pull_autostash;
                    let prune = a.settings.fetch_prune;
                    a.open_modal_with_defaults(
                        ActiveModal::PullOptions {
                            mode,
                            autostash,
                            prune,
                        },
                        ("Remote", &rem),
                        ("Branch", &br),
                        ("", ""),
                        w,
                        cx,
                    );
                }),
                cx,
            ))
            .child(tb_btn(
                "fetch",
                IconName::Download,
                t("toolbar.fetch"),
                c.info_fg,
                has_repo,
                c,
                Box::new(|a, w, cx| {
                    let prune = a.settings.fetch_prune;
                    let tags = a.settings.fetch_tags;
                    a.open_modal_with_defaults(
                        ActiveModal::FetchOptions {
                            all_remotes: true,
                            prune,
                            tags,
                        },
                        ("Remote", "origin"),
                        ("", ""),
                        ("", ""),
                        w,
                        cx,
                    );
                }),
                cx,
            ))
            .child(tb_btn(
                "sync",
                IconName::ArrowUpDown,
                t("toolbar.sync"),
                c.accent,
                has_repo,
                c,
                Box::new(|a, _, cx| a.sync_repo(cx)),
                cx,
            ))
            .child(tb_btn(
                "push",
                IconName::ArrowUp,
                t("toolbar.push"),
                c.accent,
                has_repo,
                c,
                Box::new(|a, _, cx| a.push_default(cx)),
                cx,
            ))
            .child(vsep(c.border));
    }

    if groups.commit {
        row = row
            .child(tb_btn(
                "commit",
                IconName::Check,
                t("commit.button"),
                c.added_fg,
                has_repo,
                c,
                Box::new(|a, _, cx| a.open_commit_dialog(cx)),
                cx,
            ))
            .child(vsep(c.border))
            .child(tb_btn(
                "stage",
                IconName::Plus,
                t("toolbar.stage"),
                c.added_fg,
                has_repo,
                c,
                Box::new(|a, _, cx| a.stage_selected_files(cx)),
                cx,
            ))
            .child(tb_btn_inner(
                "index-editor",
                IconName::FilePen,
                t("toolbar.index_editor"),
                c.fg,
                has_repo,
                index_editor_active,
                c,
                Box::new(|a, w, cx| a.toggle_index_editor_view(w, cx)),
                cx,
            ))
            .child(tb_btn(
                "unstage",
                IconName::Minus,
                t("toolbar.unstage"),
                c.fg,
                has_repo,
                c,
                Box::new(|a, _, cx| a.unstage_selected_files(cx)),
                cx,
            ))
            .child(vsep(c.border))
            .child(tb_btn(
                "discard",
                IconName::RotateCcw,
                t("toolbar.discard"),
                c.conflict_fg,
                has_repo,
                c,
                Box::new(|a, _, cx| a.confirm_discard_selected(cx)),
                cx,
            ))
            .child(vsep(c.border));
    }

    row
}
