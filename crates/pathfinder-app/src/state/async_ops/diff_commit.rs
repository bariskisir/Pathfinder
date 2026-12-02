use crate::state::PathFinderApp;
use crate::state::repo_tab::{compute_file_diff, load_commit_detail};
use gpui_kit::{AsyncApp, Context, WeakEntity};
use std::rc::Rc;

impl PathFinderApp {
    /// Asynchronously reloads the diff for the currently selected file with cancellation guard.
    pub fn reload_active_diff_async(&mut self, cx: &mut Context<Self>) {
        let diff_opts = self.diff_options();
        let Some(tab) = self.active_tab_mut() else {
            return;
        };
        tab.selected_diff_lines.clear();
        tab.previewing_stash = None;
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
                        let (scope, diffs) = compute_file_diff(
                            &repo,
                            Some(&first_file),
                            requested_scope,
                            &diff_opts,
                        );
                        (scope, diffs, eol)
                    })
                    .await;

                let _ = this.update(cx, |app, cx| {
                    if my_gen == app.diff_gen
                        && let Some(tab) = app
                            .tabs
                            .iter_mut()
                            .find(|t| t.repo.root() == canonical_root.as_path())
                        && tab.previewing_stash.is_none()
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
        let Some(tab) = self.active_tab_mut() else {
            return;
        };
        tab.selected_commit_hash = Some(hash.clone());
        tab.selected_commit_file_idx = 0;
        tab.selected_commit_files = Rc::new(Vec::new());
        tab.selected_commit_diffs = Rc::new(Vec::new());
        tab.selected_commit_sig = None;
        tab.selected_commit_note = None;
        let repo = tab.repo.clone();
        let canonical_root = repo.root().to_path_buf();

        self.commit_gen = self.commit_gen.wrapping_add(1);
        let my_gen = self.commit_gen;
        cx.notify();

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let detail = cx
                    .background_executor()
                    .spawn(async move { load_commit_detail(&repo, &hash, &diff_opts) })
                    .await;

                let _ = this.update(cx, |app, cx| {
                    if my_gen == app.commit_gen
                        && let Some(tab) = app
                            .tabs
                            .iter_mut()
                            .find(|t| t.repo.root() == canonical_root.as_path())
                    {
                        tab.apply_commit_detail(detail);
                        cx.notify();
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

        self.commit_gen = self.commit_gen.wrapping_add(1);
        let my_gen = self.commit_gen;
        cx.notify();

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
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
                    if my_gen == app.commit_gen
                        && let Some(tab) = app
                            .tabs
                            .iter_mut()
                            .find(|t| t.repo.root() == canonical_root.as_path())
                    {
                        tab.selected_commit_diffs = Rc::new(diffs);
                        cx.notify();
                    }
                });
            },
        )
        .detach();
    }
}
