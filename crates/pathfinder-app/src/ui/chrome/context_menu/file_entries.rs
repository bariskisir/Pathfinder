use super::{CtxEntry, citem, file_extra};
use crate::state::{ActiveModal, PathFinderApp};

pub(super) fn build_file_entries(
    app: &PathFinderApp,
    path: String,
    is_staged: bool,
    is_unstaged: bool,
    is_untracked: bool,
    is_conflict: bool,
) -> Vec<CtxEntry> {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();

    let selected_paths: Vec<String> = app
        .active_tab()
        .map(|t| t.selected_files.clone())
        .filter(|sel| !sel.is_empty() && sel.iter().any(|s| s == &path))
        .unwrap_or_else(|| vec![path.clone()]);
    let (can_stage, any_staged, any_conflict) = if selected_paths.len() > 1 {
        if let Some(tab) = app.active_tab() {
            let mut stg_can = false;
            let mut stg = false;
            let mut conf = false;
            for sp in &selected_paths {
                if let Some(e) = tab.status.entries.iter().find(|e| &e.path == sp) {
                    stg_can |= e.is_unstaged() || e.is_untracked() || e.is_conflict;
                    stg |= e.is_staged();
                    conf |= e.is_conflict;
                }
            }
            (stg_can, stg, conf)
        } else {
            (
                is_unstaged || is_untracked || is_conflict,
                is_staged,
                is_conflict,
            )
        }
    } else {
        (
            is_unstaged || is_untracked || is_conflict,
            is_staged,
            is_conflict,
        )
    };

    let p_ren = path.clone();
    let p_del = selected_paths.clone();
    let p_cs = path.clone();
    let p_cmp = path.clone();

    let mut out = vec![
        citem(
            "f-cmp",
            t("ctx.file.compare"),
            false,
            Box::new(move |a, _, cx| a.open_file_compare(Some(p_cmp.clone()), cx)),
        ),
        CtxEntry::Separator,
    ];
    if can_stage {
        out.push(citem(
            "f-stg",
            t("menu.local.stage"),
            false,
            Box::new(|a, _, cx| a.stage_selected_files(cx)),
        ));
    }
    if any_staged {
        out.push(citem(
            "f-ustg",
            t("menu.local.unstage"),
            false,
            Box::new(|a, _, cx| a.unstage_selected_files(cx)),
        ));
    }
    out.extend([
        citem(
            "f-cmt",
            t("menu.local.commit"),
            false,
            Box::new(|a, _, cx| a.open_commit_dialog(cx)),
        ),
        citem(
            "f-idx",
            t("menu.local.index_editor"),
            false,
            Box::new(crate::state::PathFinderApp::open_index_editor),
        ),
    ]);
    if any_conflict {
        out.extend([
            CtxEntry::Separator,
            citem(
                "f-cs",
                t("menu.local.conflict_solver"),
                false,
                Box::new(move |a, _, cx| a.open_conflict_solver(Some(p_cs.clone()), cx)),
            ),
            citem(
                "f-ours",
                t("menu.local.resolve_ours"),
                false,
                Box::new(|a, _, cx| a.resolve_selected_conflict_side(false, cx)),
            ),
            citem(
                "f-theirs",
                t("menu.local.resolve_theirs"),
                false,
                Box::new(|a, _, cx| a.resolve_selected_conflict_side(true, cx)),
            ),
        ]);
    }
    out.extend([
        CtxEntry::Separator,
        citem(
            "f-stash",
            t("ctx.file.stash_selected"),
            false,
            Box::new(|a, w, cx| {
                a.open_modal_with_defaults(
                    ActiveModal::SaveStash {
                        include_untracked: true,
                        keep_index: false,
                        selected_only: true,
                    },
                    ("Message", ""),
                    ("", ""),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        citem(
            "f-ren",
            t("menu.local.rename_file"),
            false,
            Box::new(move |a, w, cx| {
                a.open_modal_with_defaults(
                    ActiveModal::RenameFile {
                        path: p_ren.clone(),
                    },
                    ("New path", &p_ren),
                    ("", ""),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        citem(
            "f-disc",
            t("menu.local.discard"),
            true,
            Box::new(|a, _, cx| a.confirm_discard_selected(cx)),
        ),
        citem(
            "f-del",
            t("menu.local.delete_file"),
            true,
            Box::new(move |a, _, cx| {
                a.modal = ActiveModal::DeleteFileConfirm {
                    paths: p_del.clone(),
                };
                cx.notify();
            }),
        ),
        CtxEntry::Separator,
    ]);
    file_extra::append_file_extra_entries(&mut out, app, path, selected_paths, is_untracked);
    out
}
