use crate::foundation::Perspective;
use crate::git::GitRepository;
use crate::state::repo_tab::RepoTabState;
use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use gpui_kit::{AsyncApp, Context, WeakEntity};
use std::path::PathBuf;
use std::rc::Rc;

impl PathFinderApp {
    pub fn open_repository_path(&mut self, path: PathBuf, cx: &mut Context<Self>) -> anyhow::Result<()> {
        self.open_repository_then(path, false, cx)
    }

    pub(crate) fn open_repository_then(
        &mut self,
        path: PathBuf,
        pull: bool,
        cx: &mut Context<Self>,
    ) -> anyhow::Result<()> {
        if !self.git_installation.is_available() {
            self.modal = ActiveModal::GitMissing;
            cx.notify();
            anyhow::bail!("{}", self.t("git_missing.title"));
        }

        if self.guard_unsaved_compare(false, cx) {
            return Ok(());
        }
        self.open_repo_gen = self.open_repo_gen.wrapping_add(1);
        if let Some(idx) = self.tabs.iter().position(|t| t.repo.root() == path.as_path()) {
            self.switch_tab(idx, cx);
            self.finish_open(pull, cx);
            return Ok(());
        }

        let runner = self.runner.clone();
        let detect = self.settings.detect_renames;
        let untracked = self.settings.detect_renames_untracked;
        let include_unchanged = self.settings.file_filters.show_unchanged;
        let include_ignored = self.settings.file_filters.show_ignored;
        let display_name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.display().to_string());

        let open_lbl = self.tf("busy.opening_repo", &[("name", &display_name)]);
        self.begin_job(open_lbl, cx);
        let open_gen = self.open_repo_gen;

        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let phase1 = cx
                .background_executor()
                .spawn(async move {
                    let repo = GitRepository::open(&path, runner)?.with_rename_detection(detect, untracked);
                    RepoTabState::load_fast(repo, include_unchanged, include_ignored)
                })
                .await;

            let _ = this.update(cx, |app, cx| {
                app.end_job(cx);
                if app.open_repo_gen != open_gen {
                    return;
                }
                match phase1 {
                    Ok(fast) => {
                        let canonical_root = fast.repo.root().to_path_buf();
                        if let Some(existing_idx) =
                            app.tabs.iter().position(|t| t.repo.root() == canonical_root.as_path())
                        {
                            app.switch_tab(existing_idx, cx);
                            app.finish_open(pull, cx);
                            return;
                        }

                        if matches!(
                            app.modal,
                            ActiveModal::CommitInspector { .. } | ActiveModal::StashInspector { .. }
                        ) {
                            app.return_commit_inspector = None;
                            app.close_inspector_modal(cx);
                        }
                        if app.guard_unsaved_compare(false, cx) {
                            return;
                        }
                        app.close_all_detached_detail_windows(cx);
                        app.dismiss_clean_dialog();
                        app.store_commit_draft(cx);
                        app.tabs.clear();
                        app.refresh_gen = app.refresh_gen.wrapping_add(1);
                        app.wt_prefetch_gen = app.wt_prefetch_gen.wrapping_add(1);
                        app.commit_gen = app.commit_gen.wrapping_add(1);
                        app.commit_file_gen = app.commit_file_gen.wrapping_add(1);
                        app.commit_prefetch_gen = app.commit_prefetch_gen.wrapping_add(1);
                        app.stash_gen = app.stash_gen.wrapping_add(1);
                        app.journal_load_gen = app.journal_load_gen.wrapping_add(1);
                        app.refresh_in_flight = false;
                        app.file_selection_anchor = None;
                        app.file_selection_cursor = None;

                        let primary_remote_url = fast
                            .remotes
                            .iter()
                            .find(|r| r.name == "origin")
                            .or_else(|| fast.remotes.first())
                            .map(|r| r.fetch_url.clone());
                        let tab = RepoTabState::from_fast_snapshot(fast);
                        app.repo_remote_urls.insert(canonical_root.clone(), primary_remote_url);
                        app.tabs.push(tab);
                        app.active_tab_idx = 0;
                        app.selected_repo_path = Some(canonical_root.clone());

                        app.active_repo_dirs_expanded = false;
                        app.settings.set_active_open_repo(canonical_root);
                        app.restore_commit_draft(cx);
                        app.finish_open(pull, cx);
                        app.persist_settings();

                        match app.perspective {
                            Perspective::WorkingTree | Perspective::Review => {
                                app.reload_active_diff_async(cx);
                            }
                            Perspective::LogGraph | Perspective::Agents => {
                                app.load_log_page_async(0, cx);
                            }
                            Perspective::Workflow => {
                                app.reload_active_diff_async(cx);
                                app.load_log_page_async(0, cx);
                            }
                        }
                        cx.notify();
                    }
                    Err(err) => {
                        app.notify_toast(ToastKind::Error, err.to_string(), cx);
                    }
                }
            });
        })
        .detach();

        Ok(())
    }

    fn finish_open(&self, pull: bool, cx: &mut Context<Self>) {
        if pull && let Some(wh) = self.detail_windows.main_window {
            let origin = self.active_session();
            let generation = self.open_repo_gen;
            self.defer_in_window(
                wh,
                move |a, w, cx| {
                    if a.active_session() == origin
                        && a.open_repo_gen == generation
                        && !a.has_blocking_main_modal()
                    {
                        a.open_pull_options(w, cx);
                    }
                },
                cx,
            );
        }
    }

    pub(crate) fn store_commit_draft(&mut self, cx: &Context<Self>) {
        if let Some(root) = self.active_tab().map(|t| t.repo.root().to_owned()) {
            let draft = self.commit_message_input.read(cx).value().to_string();
            if draft.is_empty() {
                self.commit_drafts.remove(&root);
            } else {
                self.commit_drafts.insert(root, draft);
            }
        }
    }

    pub(crate) fn restore_commit_draft(&self, cx: &mut Context<Self>) {
        if let Some(wh) = self.detail_windows.main_window {
            let origin = self.active_session();
            self.defer_in_window(
                wh,
                move |a, w, cx| {
                    if a.active_session() == origin {
                        let draft = a
                            .active_tab()
                            .and_then(|t| a.commit_drafts.get(t.repo.root()))
                            .cloned()
                            .unwrap_or_default();
                        a.commit_message_input.update(cx, |s, cx| s.set_value(draft, w, cx));
                    }
                },
                cx,
            );
        }
    }

    pub fn load_full_directory_tree_async(&mut self, cx: &mut Context<Self>) {
        let Some(tab) = self.active_tab_mut() else {
            return;
        };
        let repo = tab.repo.clone();
        let status = tab.status.clone();
        tab.tree_request = tab.tree_request.wrapping_add(1);
        let request = (tab.session_id, tab.tree_request);
        let refresh = self.refresh_gen;
        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let tree = cx.background_executor().spawn(async move { repo.directory_tree(&status).ok() }).await;
            if let Some(tree) = tree {
                let _ = this.update(cx, |app, cx| {
                    if app.refresh_gen != refresh
                        || app.active_tab().is_none_or(|tab| (tab.session_id, tab.tree_request) != request)
                    {
                        return;
                    }
                    if let Some(tab) = app.active_tab_mut() {
                        tab.dir_tree = Rc::new(tree);
                        tab.dir_tree_full_loaded = true;
                        cx.notify();
                    }
                });
            }
        })
        .detach();
    }

    pub fn open_repository_picker(&mut self, cx: &mut Context<Self>) {
        self.open_menu = None;
        let picker_title = self.t("menu.repo.open").trim_end_matches("...").to_string();
        cx.notify();
        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let folder = cx
                .background_executor()
                .spawn(async move { rfd::FileDialog::new().set_title(&picker_title).pick_folder() })
                .await;
            if let Some(dir) = folder {
                let _ = this.update(cx, |app, cx| {
                    if let Err(err) = app.open_repository_path(dir, cx) {
                        app.notify_toast(ToastKind::Error, err.to_string(), cx);
                    }
                });
            }
        })
        .detach();
    }
}
