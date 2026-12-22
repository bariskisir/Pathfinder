use crate::state::{ActiveModal, LogRefScope, PathFinderApp, ToastKind};
use gpui_kit::{AppContext, Context, WeakEntity, Window};
use pathfinder_core::Perspective;
use std::path::PathBuf;

impl PathFinderApp {
    pub fn open_edit_ignore_file_modal(
        &mut self,
        local_exclude: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_menu = None;
        self.context_menu = None;
        let Some(repo) = self.active_tab().map(|t| t.repo.clone()) else {
            return;
        };
        let wh = window.window_handle();
        self.begin_job(self.t("busy.loading_ignore").to_string(), cx);
        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut gpui_kit::AsyncApp| {
                let res = cx
                    .background_executor()
                    .spawn(async move { repo.read_ignore_file(local_exclude) })
                    .await;
                let _ = cx.update_window(wh, |_, window, cx| {
                    let _ = this.update(cx, |app, cx| {
                        app.end_job(cx);
                        match res {
                            Ok(content) => {
                                app.code_editor_input.update(cx, |s, cx| {
                                    s.set_highlighter("", cx);
                                    s.set_value(content, window, cx);
                                });
                                app.modal = ActiveModal::EditIgnoreFile { local_exclude };
                                cx.notify();
                            }
                            Err(e) => app.notify_toast(ToastKind::Error, e.to_string(), cx),
                        }
                    });
                });
            },
        )
        .detach();
    }

    pub fn open_scan_repos_modal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let default_dir = self
            .active_tab()
            .and_then(|t| {
                t.repo
                    .root()
                    .parent()
                    .map(|p| p.to_string_lossy().into_owned())
            })
            .unwrap_or_default();
        self.open_modal_with_defaults(
            ActiveModal::ScanRepos {
                found: Vec::new(),
                selected: Vec::new(),
                target_group: "Repositories".to_string(),
            },
            ("Root Directory", &default_dir),
            ("", ""),
            ("", ""),
            window,
            cx,
        );
    }

    pub fn scan_repos_in_dir_async(&mut self, dir: PathBuf, cx: &mut Context<Self>) {
        if !dir.is_dir() {
            let msg = self.t("toast.fields_required").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        }
        self.begin_job(self.t("busy.scanning_repos").to_string(), cx);
        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut gpui_kit::AsyncApp| {
                let found = cx
                    .background_executor()
                    .spawn(async move { pathfinder_git::scan_git_repositories(&dir, 4) })
                    .await;
                let _ = this.update(cx, |app, cx| {
                    app.end_job(cx);
                    let selected = vec![true; found.len()];
                    let count_s = found.len().to_string();
                    let target_group = match &app.modal {
                        ActiveModal::ScanRepos { target_group, .. } => target_group.clone(),
                        _ => "Repositories".to_string(),
                    };
                    app.modal = ActiveModal::ScanRepos {
                        found,
                        selected,
                        target_group,
                    };
                    let msg = app.tf("toast.scan_repos_found", &[("count", &count_s)]);
                    app.notify_toast(ToastKind::Info, msg, cx);
                    cx.notify();
                });
            },
        )
        .detach();
    }

    pub fn add_scanned_repos(&mut self, cx: &mut Context<Self>) {
        let (paths, group) = match &self.modal {
            ActiveModal::ScanRepos {
                found,
                selected,
                target_group,
            } => {
                let picked: Vec<PathBuf> = found
                    .iter()
                    .zip(selected.iter())
                    .filter(|&(_, &ok)| ok)
                    .map(|(p, _)| p.clone())
                    .collect();
                (picked, target_group.clone())
            }
            _ => return,
        };
        if paths.is_empty() {
            let msg = self.t("toast.select_repo_first").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        }
        let count_s = paths.len().to_string();
        for p in &paths {
            self.settings.register_repo(p.clone());
            if !group.trim().is_empty() {
                self.settings.assign_repo_group(p, &group);
            }
        }
        self.persist_settings();
        self.refresh_closed_repo_remote_urls_async(cx);
        self.modal = ActiveModal::None;
        let msg = self.tf("toast.added_repos", &[("count", &count_s)]);
        self.notify_toast(ToastKind::Success, msg, cx);
        cx.notify();
    }

    pub fn set_log_ref_scope(&mut self, scope: LogRefScope, cx: &mut Context<Self>) {
        if let Some(tab) = self.active_tab_mut() {
            tab.log_ref_scope = scope;
            tab.log_checked_refs.clear();
            tab.log_page_offset = 0;
        }
        self.load_log_page_async(0, cx);
    }

    /// Toggles a branch / tag checkbox in the Log Graph; checked refs define the visible graph.
    pub fn toggle_log_checked_ref(&mut self, name: &str, cx: &mut Context<Self>) {
        if let Some(tab) = self.active_tab_mut() {
            if let Some(pos) = tab.log_checked_refs.iter().position(|r| r == name) {
                tab.log_checked_refs.remove(pos);
            } else {
                tab.log_checked_refs.push(name.to_string());
            }
            tab.log_page_offset = 0;
        }
        self.load_log_page_async(0, cx);
    }

    pub fn toggle_log_date_order(&mut self, cx: &mut Context<Self>) {
        if let Some(tab) = self.active_tab_mut() {
            tab.log_date_order = !tab.log_date_order;
            tab.log_page_offset = 0;
        }
        self.load_log_page_async(0, cx);
    }

    pub fn inspect_commit_popup(&mut self, hash: String, cx: &mut Context<Self>) {
        self.open_menu = None;
        self.menu_scroll_offset = 0;
        self.context_menu = None;
        self.context_menu_scroll_offset = 0;
        self.commit_inspector_focus = crate::state::SplitFocusArea::List;
        self.commit_inspector_files_scroll
            .set_offset(gpui_kit::point(gpui_kit::px(0.0), gpui_kit::px(0.0)));
        if let Some(tab) = self.active_tab() {
            tab.commit_diff_scroll_handle
                .base_handle()
                .set_offset(gpui_kit::point(gpui_kit::px(0.0), gpui_kit::px(0.0)));
        }
        self.detail_windows.focus_inspector = true;
        self.modal = ActiveModal::CommitInspector {
            hash: hash.clone(),
            selected_file_idx: 0,
        };
        self.select_commit_async(hash, cx);
    }

    pub fn reveal_commit_in_log(&mut self, hash: String, cx: &mut Context<Self>) {
        self.modal = ActiveModal::None;
        self.activate_main_window(cx);
        self.set_perspective(Perspective::LogGraph, cx);
        self.select_commit_async(hash, cx);
    }
}
