use crate::state::PathFinderApp;
use crate::state::repo_tab::{compute_file_diff, load_commit_detail};
use gpui_kit::{AsyncApp, Context, WeakEntity};
use std::rc::Rc;

impl PathFinderApp {
    /// Asynchronously reloads the diff for the currently selected file with cancellation guard.
    pub fn reload_active_diff_async(&mut self, cx: &mut Context<Self>) {
        let diff_opts = self.diff_options();
        let auto_scope = self.settings.diff_scope_automatic;
        let Some(tab) = self.active_tab_mut() else {
            return;
        };
        tab.selected_diff_lines.clear();
        let Some(first_file) = tab.selected_files.first().cloned() else {
            tab.current_diffs = Rc::new(Vec::new());
            cx.notify();
            return;
        };
        let repo = tab.repo.clone();
        let canonical_root = repo.root().to_path_buf();
        let requested_scope = tab.diff_scope.clone();

        self.diff_gen = self.diff_gen.wrapping_add(1);
        let my_gen = self.diff_gen;

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let (resolved_scope, diffs, eol) = cx
                    .background_executor()
                    .spawn(async move {
                        let eol = repo.detect_file_eol(&first_file);
                        let (scope, diffs) = if auto_scope {
                            compute_file_diff(&repo, Some(&first_file), requested_scope, &diff_opts)
                        } else {
                            let d = repo
                                .diff(&requested_scope, Some(&first_file), &diff_opts)
                                .unwrap_or_default();
                            (requested_scope, d)
                        };
                        (scope, diffs, eol)
                    })
                    .await;

                let _ = this.update(cx, |app, cx| {
                    if my_gen == app.diff_gen
                        && let Some(tab) = app
                            .tabs
                            .iter_mut()
                            .find(|t| t.repo.root() == canonical_root.as_path())
                    {
                        tab.diff_scope = resolved_scope;
                        tab.current_diffs = Rc::new(diffs);
                        tab.current_file_eol = eol;
                        cx.notify();
                    }
                });
            },
        )
        .detach();
    }

    /// Asynchronously loads signature, note, changed files, and patch diff for a commit.
    pub fn select_commit_async(&mut self, hash: String, cx: &mut Context<Self>) {
        let diff_opts = self.diff_options();
        let (repo, canonical_root, reuse_loaded) = {
            let Some(tab) = self.active_tab_mut() else {
                return;
            };
            let same_hash = tab.selected_commit_hash.as_deref() == Some(hash.as_str());
            if same_hash && tab.loading_commit_hash.as_deref() == Some(hash.as_str()) {
                // Click 1 already kicked off this exact commit's load; don't cancel or wipe it.
                cx.notify();
                return;
            }
            if same_hash && !tab.selected_commit_files.is_empty() {
                let needs_first_diff =
                    tab.selected_commit_file_idx != 0 || tab.selected_commit_diffs.is_empty();
                (
                    tab.repo.clone(),
                    tab.repo.root().to_path_buf(),
                    Some(needs_first_diff),
                )
            } else {
                tab.selected_commit_hash = Some(hash.clone());
                tab.loading_commit_hash = Some(hash.clone());
                tab.selected_commit_file_idx = 0;
                tab.selected_commit_files = Rc::new(Vec::new());
                tab.selected_commit_diffs = Rc::new(Vec::new());
                tab.selected_commit_sig = None;
                tab.selected_commit_note = None;
                (tab.repo.clone(), tab.repo.root().to_path_buf(), None)
            }
        };
        if let Some(needs_first_diff) = reuse_loaded {
            if needs_first_diff {
                self.select_commit_file_async(0, cx);
            } else {
                cx.notify();
            }
            return;
        }

        self.commit_gen = self.commit_gen.wrapping_add(1);
        self.commit_file_gen = self.commit_file_gen.wrapping_add(1);
        let my_gen = self.commit_gen;
        cx.notify();

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let detail = cx
                    .background_executor()
                    .spawn(async move { load_commit_detail(&repo, &hash, &diff_opts) })
                    .await;

                let _ = this.update(cx, |app, cx| {
                    if let Some(tab) = app
                        .tabs
                        .iter_mut()
                        .find(|t| t.repo.root() == canonical_root.as_path())
                    {
                        let same =
                            tab.selected_commit_hash.as_deref() == Some(detail.hash.as_str());
                        if my_gen == app.commit_gen
                            || (same && tab.selected_commit_files.is_empty())
                        {
                            tab.apply_commit_detail(detail);
                            app.commit_inspector_change_idx = 0;
                            cx.notify();
                        } else if same
                            && tab.loading_commit_hash.as_deref() == Some(detail.hash.as_str())
                        {
                            tab.loading_commit_hash = None;
                            cx.notify();
                        }
                    }
                });
            },
        )
        .detach();
    }

    /// Asynchronously loads the patch diff for one changed file inside the currently selected commit.
    pub fn select_commit_file_async(&mut self, file_idx: usize, cx: &mut Context<Self>) {
        let diff_opts = self.diff_options();
        let Some((repo, canonical_root, hash, file_path)) = self.active_tab_mut().and_then(|tab| {
            tab.selected_commit_file_idx = file_idx;
            let hash = tab.selected_commit_hash.clone()?;
            let path = tab.selected_commit_files.get(file_idx)?.path.clone();
            Some((tab.repo.clone(), tab.repo.root().to_path_buf(), hash, path))
        }) else {
            return;
        };

        self.commit_file_gen = self.commit_file_gen.wrapping_add(1);
        let my_gen = self.commit_file_gen;
        cx.notify();

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let hash_for_apply = hash.clone();
                let diffs = cx
                    .background_executor()
                    .spawn(async move {
                        repo.diff(
                            &pathfinder_git::DiffScope::Commit(hash),
                            Some(&file_path),
                            &diff_opts,
                        )
                        .unwrap_or_default()
                    })
                    .await;

                let _ = this.update(cx, |app, cx| {
                    if my_gen == app.commit_file_gen
                        && let Some(tab) = app
                            .tabs
                            .iter_mut()
                            .find(|t| t.repo.root() == canonical_root.as_path())
                        && tab.selected_commit_hash.as_deref() == Some(hash_for_apply.as_str())
                    {
                        tab.selected_commit_overview_ruler = Rc::new(
                            crate::ui::views::overview_ruler::compute_diff_overview_ruler(
                                diffs.first(),
                            ),
                        );
                        tab.selected_commit_diffs = Rc::new(diffs);
                        app.commit_inspector_change_idx = 0;
                        cx.notify();
                    }
                });
            },
        )
        .detach();
    }
}
