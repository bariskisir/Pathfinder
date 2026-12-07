use super::{CtxEntry, citem_ext, citem_indented, repo_extra};
use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use pathfinder_core::{Perspective, PlatformKind, platform};
use std::path::PathBuf;

pub(super) fn build_repo_entries(
    app: &PathFinderApp,
    path: PathBuf,
    name: String,
    is_open: bool,
    favorite: bool,
) -> Vec<CtxEntry> {
    let cat = &app.catalog;
    let t = |k: &str| cat.t(k).to_string();
    let mod_key = platform::primary_modifier_label();
    let close_sc = match platform::current_platform() {
        PlatformKind::MacOs => "⌘W".to_string(),
        PlatformKind::Windows | PlatformKind::Linux => "Ctrl+F4".to_string(),
    };

    let p_open = path.clone();
    let p_new_win = path.clone();
    let p_exp = path.clone();
    let p_term = path.clone();
    let p_pwsh = path.clone();
    let p_gitbash = path.clone();
    let p_reveal = path.clone();
    let p_vscode = path.clone();
    let p_close = path.clone();
    let p_log = path.clone();
    let p_pull = path.clone();

    let mut out = vec![
        citem_ext(
            "repo-open",
            t("ctx.repo.open"),
            "",
            !is_open,
            false,
            Box::new(move |a, _, cx| a.open_repo_bookmark(&p_open, cx)),
        ),
        citem_ext(
            "repo-open-new-win",
            t("ctx.repo.open_new_window"),
            "",
            !is_open,
            false,
            Box::new(move |a, w, cx| {
                a.open_repository_in_new_window(p_new_win.clone(), w, cx);
            }),
        ),
        CtxEntry::GroupLabel(t("ctx.repo.open_section")),
        citem_indented(
            "repo-exp",
            t("ctx.repo.open_explorer"),
            Box::new(move |a, _, cx| {
                if let Err(e) = platform::open_in_file_manager(&p_exp) {
                    a.notify_toast(ToastKind::Error, e.to_string(), cx);
                }
            }),
        ),
        citem_indented(
            "repo-term",
            t("ctx.repo.open_terminal"),
            Box::new(move |a, _, cx| {
                if let Err(e) = platform::open_in_terminal(&p_term) {
                    a.notify_toast(ToastKind::Error, e.to_string(), cx);
                }
            }),
        ),
        citem_indented(
            "repo-pwsh",
            t("ctx.repo.open_powershell"),
            Box::new(move |a, _, cx| {
                if let Err(e) = platform::open_in_powershell(&p_pwsh) {
                    a.notify_toast(ToastKind::Error, e.to_string(), cx);
                }
            }),
        ),
        citem_indented(
            "repo-gitbash",
            t("ctx.repo.open_git_shell"),
            Box::new(move |a, _, cx| {
                let git_exe = a.runner.git_executable().to_path_buf();
                if let Err(e) = platform::open_in_git_bash(&p_gitbash, &git_exe) {
                    a.notify_toast(ToastKind::Error, e.to_string(), cx);
                }
            }),
        ),
        citem_indented(
            "repo-reveal",
            t("ctx.repo.reveal_explorer"),
            Box::new(move |a, _, cx| {
                if let Err(e) = platform::reveal_in_file_manager(&p_reveal) {
                    a.notify_toast(ToastKind::Error, e.to_string(), cx);
                }
            }),
        ),
        citem_indented(
            "repo-vscode",
            t("ctx.repo.open_vscode"),
            Box::new(move |a, _, cx| {
                if let Err(e) = platform::open_in_vscode(&p_vscode) {
                    a.notify_toast(ToastKind::Error, e.to_string(), cx);
                }
            }),
        ),
        citem_ext(
            "repo-close",
            t("ctx.repo.close"),
            close_sc,
            is_open,
            false,
            Box::new(move |a, _, cx| a.close_repo_by_path(&p_close, cx)),
        ),
        CtxEntry::Separator,
    ];

    if is_open {
        out.push(citem_ext(
            "repo-commit",
            t("menu.local.commit"),
            format!("{mod_key}+K"),
            true,
            false,
            Box::new(|a, _, cx| a.open_commit_dialog(cx)),
        ));
    }

    out.extend([
        citem_ext(
            "repo-log",
            t("ctx.repo.log"),
            format!("{mod_key}+L"),
            true,
            false,
            Box::new(move |a, _, cx| {
                if !is_open {
                    a.switch_to_open_repo_or_open(&p_log, cx);
                }
                a.set_perspective(Perspective::LogGraph, cx);
            }),
        ),
        citem_ext(
            "repo-pull",
            t("menu.remote.pull_options"),
            "Alt+Page Down",
            true,
            false,
            Box::new(move |a, w, cx| {
                a.switch_to_open_repo_or_open(&p_pull, cx);
                let br = a
                    .active_tab()
                    .and_then(|tab| tab.status.branch.head_name.clone())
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
                    ("Remote", ""),
                    ("Branch", &br),
                    ("", ""),
                    w,
                    cx,
                );
            }),
        ),
        citem_ext(
            "repo-push",
            t("menu.remote.push"),
            "Alt+Page Up",
            is_open,
            false,
            Box::new(|a, _, cx| a.request_push_default(cx)),
        ),
    ]);

    if is_open {
        out.push(citem_ext(
            "repo-sync",
            t("ctx.repo.sync"),
            format!("{mod_key}+Y"),
            true,
            false,
            Box::new(|a, _, cx| a.sync_repo(cx)),
        ));
        out.push(CtxEntry::Separator);
        out.push(citem_ext(
            "repo-refresh",
            t("menu.repo.refresh"),
            "F5",
            true,
            false,
            Box::new(|a, _, cx| a.refresh_active_repo(cx)),
        ));
    }

    out.push(CtxEntry::Separator);
    repo_extra::append_repo_tail_entries(&mut out, app, path, name, is_open, favorite);
    out
}
