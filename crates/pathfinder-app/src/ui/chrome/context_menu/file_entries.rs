use super::{CtxEntry, citem_ext, citem_indented, file_extra};
use crate::state::{ActiveModal, PathFinderApp};
use crate::ui::widgets::AppActionFn;
use gpui_kit::{Context, Window};
use pathfinder_core::{Perspective, platform};

pub(super) struct FileMenuSpec {
    pub path: String,
    pub selected_paths: Vec<String>,
    pub is_log_graph: bool,
    pub commit_context: Option<(String, usize)>,
    pub can_stage: bool,
    pub any_staged: bool,
    pub any_conflict: bool,
    pub any_tracked: bool,
    pub can_discard: bool,
    pub select_before_action: bool,
}

pub(super) fn wt_action(
    target_path: Option<String>,
    f: impl Fn(&mut PathFinderApp, &mut Window, &mut Context<PathFinderApp>) + 'static,
) -> AppActionFn {
    Box::new(move |app, window, cx| {
        if let Some(ref p) = target_path
            && let Some(tab) = app.active_tab_mut()
        {
            tab.selected_files = vec![p.clone()];
        }
        f(app, window, cx);
    })
}

pub(super) fn build_file_entries(
    app: &PathFinderApp,
    path: String,
    is_staged: bool,
    is_unstaged: bool,
    is_untracked: bool,
    is_conflict: bool,
) -> Vec<CtxEntry> {
    let selected_paths: Vec<String> = app
        .active_tab()
        .map(|t| t.selected_files.clone())
        .filter(|sel| !sel.is_empty() && sel.iter().any(|s| s == &path))
        .unwrap_or_else(|| vec![path.clone()]);
    let (can_stage, any_staged, any_conflict, any_tracked) = if selected_paths.len() > 1 {
        if let Some(tab) = app.active_tab() {
            let mut stg_can = false;
            let mut stg = false;
            let mut conf = false;
            let mut trk = false;
            for sp in &selected_paths {
                if let Some(e) = tab.status.entries.iter().find(|e| &e.path == sp) {
                    stg_can |= e.is_unstaged() || e.is_untracked() || e.is_conflict;
                    stg |= e.is_staged();
                    conf |= e.is_conflict;
                    trk |= !e.is_untracked();
                }
            }
            (stg_can, stg, conf, trk)
        } else {
            (
                is_unstaged || is_untracked || is_conflict,
                is_staged,
                is_conflict,
                !is_untracked,
            )
        }
    } else {
        (
            is_unstaged || is_untracked || is_conflict,
            is_staged,
            is_conflict,
            !is_untracked,
        )
    };
    let is_log_graph = !matches!(
        app.perspective,
        Perspective::WorkingTree | Perspective::Review
    );
    build_file_entries_with_spec(
        app,
        FileMenuSpec {
            path,
            selected_paths,
            is_log_graph,
            commit_context: None,
            can_stage,
            any_staged,
            any_conflict,
            any_tracked,
            can_discard: true,
            select_before_action: false,
        },
    )
}

pub(super) fn build_commit_file_entries(
    app: &PathFinderApp,
    commit_hash: String,
    path: String,
    file_idx: usize,
) -> Vec<CtxEntry> {
    let entry = app
        .active_tab()
        .and_then(|t| t.status.entries.iter().find(|e| e.path == path));
    let can_stage = entry.is_some_and(|e| e.is_unstaged() || e.is_untracked() || e.is_conflict);
    let any_staged = entry.is_some_and(pathfinder_git::FileStatusEntry::is_staged);
    let any_conflict = entry.is_some_and(|e| e.is_conflict);
    let any_tracked = entry.is_none_or(|e| !e.is_untracked());
    let can_discard = can_stage || any_staged;

    build_file_entries_with_spec(
        app,
        FileMenuSpec {
            selected_paths: vec![path.clone()],
            path,
            is_log_graph: true,
            commit_context: Some((commit_hash, file_idx)),
            can_stage,
            any_staged,
            any_conflict,
            any_tracked,
            can_discard,
            select_before_action: true,
        },
    )
}

fn build_file_entries_with_spec(app: &PathFinderApp, spec: FileMenuSpec) -> Vec<CtxEntry> {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();
    let mod_key = platform::primary_modifier_label();
    let sel_path = spec.select_before_action.then(|| spec.path.clone());

    let p_open = spec.path.clone();
    let p_reveal = spec.path.clone();
    let p_edit = spec.path.clone();
    let p_vscode = spec.path.clone();
    let p_edit_file = spec.path.clone();
    let p_cmp = spec.path.clone();
    let cmp_commit = spec.commit_context.clone();
    let p_hist = spec.path.clone();
    let p_blm = spec.path.clone();
    let blm_hash = spec.commit_context.as_ref().map(|(h, _)| h.clone());
    let p_inv = spec.path.clone();
    let p_ign = spec.path.clone();
    let p_ren = spec.path.clone();

    let open_group_key = if spec.is_log_graph {
        "ctx.file.open_from_wt"
    } else {
        "ctx.repo.open_section"
    };

    let mut out = vec![
        CtxEntry::GroupLabel(t(open_group_key)),
        citem_indented(
            "f-open",
            t("ctx.file.open_default"),
            Box::new(move |a, _, cx| a.open_repo_file_default(&p_open, cx)),
        ),
        citem_indented(
            "f-exp",
            t("ctx.repo.reveal_explorer"),
            Box::new(move |a, _, cx| a.reveal_repo_file_in_explorer(&p_reveal, cx)),
        ),
        citem_indented(
            "f-edit",
            t("ctx.file.edit"),
            Box::new(move |a, _, cx| a.open_repo_file_in_editor(&p_edit, cx)),
        ),
        citem_indented(
            "f-vscode",
            t("ctx.repo.open_vscode"),
            Box::new(move |a, _, cx| a.open_repo_file_in_vscode(&p_vscode, cx)),
        ),
    ];

    if spec.is_log_graph {
        out.push(citem_ext(
            "f-edit-file",
            t("menu.local.edit_file"),
            format!("{mod_key}+E"),
            true,
            false,
            Box::new(move |a, _, cx| a.open_repo_file_in_editor(&p_edit_file, cx)),
        ));
    }

    out.extend([
        citem_ext(
            "f-cmp",
            t("menu.query.show_changes"),
            "F4",
            true,
            false,
            Box::new(move |a, _, cx| match cmp_commit.clone() {
                Some((commit_hash, file_idx)) => {
                    a.open_commit_file_compare(commit_hash, p_cmp.clone(), file_idx, cx);
                }
                None => a.open_file_compare(Some(p_cmp.clone()), cx),
            }),
        ),
        citem_ext(
            "f-hist",
            t("toolbar.log"),
            format!("{mod_key}+L"),
            spec.any_tracked,
            false,
            Box::new(move |a, _, cx| a.open_file_history(Some(p_hist.clone()), cx)),
        ),
        citem_ext(
            "f-blm",
            t("toolbar.blame"),
            format!("{mod_key}+Shift+L"),
            spec.any_tracked,
            false,
            Box::new(move |a, _, cx| a.open_blame(Some(p_blm.clone()), blm_hash.clone(), cx)),
        ),
        citem_ext(
            "f-investigate",
            t("ctx.file.investigate"),
            format!("{mod_key}+Alt+Shift+L"),
            spec.any_tracked,
            false,
            Box::new(move |a, w, cx| a.open_investigate_view(Some(p_inv.clone()), w, cx)),
        ),
        CtxEntry::Separator,
        citem_ext(
            "f-cmt",
            t("menu.local.commit"),
            format!("{mod_key}+K"),
            true,
            false,
            Box::new(|a, _, cx| a.open_commit_dialog(cx)),
        ),
        CtxEntry::Separator,
        citem_ext(
            "f-stg",
            t("menu.local.stage"),
            format!("{mod_key}+T"),
            spec.can_stage,
            false,
            wt_action(sel_path.clone(), |a, _, cx| a.stage_selected_files(cx)),
        ),
        citem_ext(
            "f-ustg",
            t("menu.local.unstage"),
            format!("{mod_key}+Shift+T"),
            spec.any_staged,
            false,
            wt_action(sel_path.clone(), |a, _, cx| a.unstage_selected_files(cx)),
        ),
        citem_ext(
            "f-idx",
            t("menu.local.index_editor"),
            format!("{mod_key}+Alt+T"),
            true,
            false,
            wt_action(sel_path.clone(), PathFinderApp::open_index_editor),
        ),
        citem_ext(
            "f-ign",
            t("menu.local.ignore"),
            format!("{mod_key}+I"),
            true,
            false,
            Box::new(move |a, w, cx| {
                a.open_modal_with_defaults(
                    ActiveModal::AddIgnoreRule {
                        local_exclude: false,
                    },
                    ("Pattern", &p_ign),
                    ("", ""),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        citem_ext(
            "f-stash",
            t("menu.local.stash_selection"),
            "",
            true,
            false,
            wt_action(sel_path, |a, w, cx| {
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
        citem_ext(
            "f-ren",
            t("menu.local.rename_file"),
            "F2",
            true,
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
        CtxEntry::Separator,
    ]);
    file_extra::append_file_extra_entries(&mut out, app, mod_key, spec);
    out
}
