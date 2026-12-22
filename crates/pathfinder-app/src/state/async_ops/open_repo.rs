use crate::state::repo_tab::RepoTabState;
use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use gpui_kit::{AsyncApp, Context, WeakEntity};
use pathfinder_core::Perspective;
use pathfinder_git::GitRepository;
use std::path::PathBuf;
use std::rc::Rc;

impl PathFinderApp {
    /// Opens a Git repository asynchronously completely off the UI thread:
    /// - Phase 1: status (`--no-optional-locks`, `--ignored=no` by default), O(changed) dir tree,
    ///   branches, tags, remotes, stashes, lightweight journal, and off-thread watcher.
    /// - Phase 2: loads ONLY what the active perspective needs (e.g. diff in WorkingTree;
    ///   first 100-commit page in LogGraph/Workflow) — never runs full-history scans upfront.
    pub fn open_repository_path(
        &mut self,
        path: PathBuf,
        cx: &mut Context<Self>,
    ) -> anyhow::Result<()> {
        if !self.git_installation.is_available() {
            self.modal = ActiveModal::GitMissing;
            cx.notify();
            anyhow::bail!("{}", self.t("git_missing.title"));
        }

        // Already open in a tab -> activate immediately without blocking.
        if let Some(idx) = self
            .tabs
            .iter()
            .position(|t| t.repo.root() == path.as_path())
        {
            self.switch_tab(idx, cx);
            return Ok(());
        }

        let runner = self.runner.clone();
        let include_unchanged = self.settings.file_filters.show_unchanged;
        let include_ignored = self.settings.file_filters.show_ignored;
        let display_name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.display().to_string());

        let open_lbl = self.tf("busy.opening_repo", &[("name", &display_name)]);
        self.begin_job(open_lbl, cx);
        self.open_repo_gen = self.open_repo_gen.wrapping_add(1);
        let open_gen = self.open_repo_gen;

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let phase1 = cx
                    .background_executor()
                    .spawn(async move {
                        let repo = GitRepository::open(&path, runner)?;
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
                            if let Some(existing_idx) = app
                                .tabs
                                .iter()
                                .position(|t| t.repo.root() == canonical_root.as_path())
                            {
                                app.switch_tab(existing_idx, cx);
                                return;
                            }

                            // Close any previously open repository so only the selected
                            // repository remains loaded with an active file watcher.
                            if matches!(
                                app.modal,
                                ActiveModal::CommitInspector { .. }
                                    | ActiveModal::StashInspector { .. }
                            ) {
                                app.return_commit_inspector = None;
                                app.close_inspector_modal(cx);
                            }
                            app.close_all_detached_detail_windows(cx);
                            app.tabs.clear();
                            app.refresh_gen = app.refresh_gen.wrapping_add(1);
                            app.commit_gen = app.commit_gen.wrapping_add(1);
                            app.commit_file_gen = app.commit_file_gen.wrapping_add(1);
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
                            app.repo_remote_urls
                                .insert(canonical_root.clone(), primary_remote_url);
                            app.tabs.push(tab);
                            app.active_tab_idx = 0;
                            app.selected_repo_path = Some(canonical_root.clone());
                            // Newly added/opened repositories start with their directory tree collapsed.
                            app.active_repo_dirs_expanded = false;
                            app.settings.set_active_open_repo(canonical_root);
                            app.persist_settings();

                            match app.perspective {
                                Perspective::WorkingTree | Perspective::Review => {
                                    app.reload_active_diff_async(cx);
                                }
                                Perspective::LogGraph => {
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
            },
        )
        .detach();

        Ok(())
    }

    /// Lazily populates the full directory tree (`git ls-files -z`) off the UI thread
    /// only when the user actually expands the repository's directory tree chevron.
    pub fn load_full_directory_tree_async(&mut self, cx: &mut Context<Self>) {
        let Some((repo, status)) = self
            .active_tab()
            .map(|t| (t.repo.clone(), t.status.clone()))
        else {
            return;
        };
        let canonical_root = repo.root().to_path_buf();

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let tree = cx
                    .background_executor()
                    .spawn(async move { repo.directory_tree(&status).ok() })
                    .await;
                if let Some(tree) = tree {
                    let _ = this.update(cx, |app, cx| {
                        if let Some(tab) = app
                            .tabs
                            .iter_mut()
                            .find(|t| t.repo.root() == canonical_root.as_path())
                        {
                            tab.dir_tree = Rc::new(tree);
                            tab.dir_tree_full_loaded = true;
                            cx.notify();
                        }
                    });
                }
            },
        )
        .detach();
    }

    /// Launches the native OS directory picker on a background thread so the window never blocks.
    pub fn open_repository_picker(&mut self, cx: &mut Context<Self>) {
        self.open_menu = None;
        let picker_title = self.t("menu.repo.open").trim_end_matches("...").to_string();
        cx.notify();
        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let folder = cx
                    .background_executor()
                    .spawn(async move {
                        rfd::FileDialog::new()
                            .set_title(&picker_title)
                            .pick_folder()
                    })
                    .await;
                if let Some(dir) = folder {
                    let _ = this.update(cx, |app, cx| {
                        if let Err(err) = app.open_repository_path(dir, cx) {
                            app.notify_toast(ToastKind::Error, err.to_string(), cx);
                        }
                    });
                }
            },
        )
        .detach();
    }
}
