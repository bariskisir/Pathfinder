use crate::state::PathFinderApp;
use crate::state::diff_cache::{CommitDiffKey, WorkingTreeDiffKey};
use crate::state::repo_tab::{compute_file_diff, load_commit_detail};
use crate::ui::views::overview_ruler::compute_diff_overview_ruler;
use gpui_kit::{AsyncApp, Context, ScrollStrategy, WeakEntity, point, px};
use std::rc::Rc;
use std::time::Instant;

impl PathFinderApp {
    pub fn reload_active_diff_async(&mut self, cx: &mut Context<Self>) {
        self.changes_find_match_idx = None;
        let diff_opts = self.diff_options();
        self.diff_gen = self.diff_gen.wrapping_add(1);
        let my_gen = self.diff_gen;
        let now = Instant::now();
        struct WtFetchPlan {
            repo: crate::git::GitRepository,
            session: uuid::Uuid,
            status_rev: u64,
            first_file: String,
            requested_scope: crate::git::DiffScope,
            allow_fallback: bool,
        }
        let plan = {
            let Some(tab) = self.active_tab_mut() else {
                return;
            };
            tab.selected_diff_lines.clear();
            let Some(first_file) = tab.selected_files.first().cloned() else {
                tab.diff_loading = false;
                tab.current_diffs = Rc::new(Vec::new());
                tab.current_file_eol = None;
                cx.notify();
                return;
            };
            let requested_scope = tab.diff_scope.clone();
            let allow_fallback = !tab.diff_scope_explicit;
            let status_rev = tab.status_revision;
            let key = WorkingTreeDiffKey {
                status_revision: status_rev,
                path: first_file.clone(),
                requested_scope: requested_scope.clone(),
                allow_fallback,
                options: diff_opts,
            };
            if let Some(cached) = tab.diff_cache.get_working_tree(&key, now) {
                tab.diff_loading = false;
                tab.diff_scope = cached.resolved_scope;
                tab.current_diffs = cached.diffs;
                tab.current_file_eol = cached.eol;
                None
            } else {
                tab.diff_loading = true;
                Some(Box::new(WtFetchPlan {
                    repo: tab.repo.clone(),
                    session: tab.session_id,
                    status_rev,
                    first_file,
                    requested_scope,
                    allow_fallback,
                }))
            }
        };

        let Some(fetch) = plan else {
            cx.notify();
            self.prefetch_working_tree_neighbors(cx);
            return;
        };
        let WtFetchPlan { repo, session, status_rev, first_file, requested_scope, allow_fallback } = *fetch;
        cx.notify();
        let key = WorkingTreeDiffKey {
            status_revision: status_rev,
            path: first_file.clone(),
            requested_scope: requested_scope.clone(),
            allow_fallback,
            options: diff_opts,
        };
        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let (resolved_scope, diffs, eol) = cx
                .background_executor()
                .spawn(async move {
                    let eol = repo.detect_file_eol(&first_file);
                    let (scope, diffs) =
                        compute_file_diff(&repo, Some(&first_file), requested_scope, &diff_opts, allow_fallback);
                    (scope, diffs, eol)
                })
                .await;

            let _ = this.update(cx, |app, cx| {
                let diffs_rc = Rc::new(diffs);
                let mut applied_current = false;
                if let Some(tab) = app.tabs.iter_mut().find(|t| t.session_id == session) {
                    if tab.status_revision == status_rev {
                        tab.diff_cache.insert_working_tree(
                            key,
                            resolved_scope.clone(),
                            diffs_rc.clone(),
                            eol,
                            Instant::now(),
                        );
                    }
                    if my_gen == app.diff_gen {
                        tab.diff_loading = false;
                        tab.diff_scope = resolved_scope;
                        tab.current_diffs = diffs_rc;
                        tab.current_file_eol = eol;
                        applied_current = true;
                    }
                }
                if applied_current {
                    cx.notify();
                    app.prefetch_working_tree_neighbors(cx);
                }
            });
        })
        .detach();
    }

    pub fn select_commit_async(&mut self, hash: String, cx: &mut Context<Self>) {
        let diff_opts = self.diff_options();
        let (repo, canonical_root, reuse_loaded) = {
            let Some(tab) = self.active_tab_mut() else {
                return;
            };
            let same_hash = tab.selected_commit_hash.as_deref() == Some(hash.as_str());
            if same_hash && tab.loading_commit_hash.as_deref() == Some(hash.as_str()) {
                cx.notify();
                return;
            }
            if same_hash && !tab.selected_commit_files.is_empty() {
                let needs_first_diff = tab.selected_commit_file_idx != 0 || tab.selected_commit_diffs.is_empty();
                (tab.repo.clone(), tab.repo.root().to_path_buf(), Some(needs_first_diff))
            } else {
                tab.selected_commit_hash = Some(hash.clone());
                tab.loading_commit_hash = Some(hash.clone());
                tab.commit_diff_loading = true;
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
                self.prefetch_commit_file_neighbors(cx);
                cx.notify();
            }
            return;
        }

        self.log_commit_files_scroll.scroll_to_item(0, ScrollStrategy::Top);
        self.log_commit_files_scroll.base_handle().set_offset(point(px(0.0), px(0.0)));
        self.wf_commit_files_scroll.scroll_to_item(0, ScrollStrategy::Top);
        self.wf_commit_files_scroll.base_handle().set_offset(point(px(0.0), px(0.0)));
        self.commit_inspector_files_scroll.scroll_to_item(0, ScrollStrategy::Top);
        self.commit_inspector_files_scroll.base_handle().set_offset(point(px(0.0), px(0.0)));
        self.commit_gen = self.commit_gen.wrapping_add(1);
        self.commit_file_gen = self.commit_file_gen.wrapping_add(1);
        let my_gen = self.commit_gen;
        cx.notify();

        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let detail =
                cx.background_executor().spawn(async move { load_commit_detail(&repo, &hash, &diff_opts) }).await;

            let _ = this.update(cx, |app, cx| {
                let mut should_prefetch = false;
                if let Some(tab) = app.tabs.iter_mut().find(|t| t.repo.root() == canonical_root.as_path()) {
                    let same = tab.selected_commit_hash.as_deref() == Some(detail.hash.as_str());
                    if my_gen == app.commit_gen || (same && tab.selected_commit_files.is_empty()) {
                        let first_path = detail.files.first().map(|f| f.path.clone());
                        let commit_hash = detail.hash.clone();
                        tab.apply_commit_detail(detail);
                        if let Some(path) = first_path {
                            tab.diff_cache.insert_commit(
                                CommitDiffKey { commit_hash, path, options: diff_opts },
                                tab.selected_commit_diffs.clone(),
                                tab.selected_commit_overview_ruler.clone(),
                                Instant::now(),
                            );
                        }
                        app.commit_inspector_change_idx = 0;
                        should_prefetch = true;
                        cx.notify();
                    } else if same && tab.loading_commit_hash.as_deref() == Some(detail.hash.as_str()) {
                        tab.loading_commit_hash = None;
                        tab.commit_diff_loading = false;
                        cx.notify();
                    }
                }
                if should_prefetch {
                    app.prefetch_commit_file_neighbors(cx);
                }
            });
        })
        .detach();
    }

    pub fn select_commit_file_async(&mut self, file_idx: usize, cx: &mut Context<Self>) {
        let diff_opts = self.diff_options();
        let now = Instant::now();
        struct CommitFetchPlan {
            repo: crate::git::GitRepository,
            canonical_root: std::path::PathBuf,
            hash: String,
            file_path: String,
        }
        let Some(plan) = self.active_tab_mut().and_then(|tab| {
            let hash = tab.selected_commit_hash.clone()?;
            let file_path = tab.selected_commit_files.get(file_idx)?.path.clone();
            tab.selected_commit_file_idx = file_idx;
            let key = CommitDiffKey { commit_hash: hash.clone(), path: file_path.clone(), options: diff_opts };
            if let Some(cached) = tab.diff_cache.get_commit(&key, now) {
                tab.selected_commit_diffs = cached.diffs;
                tab.selected_commit_overview_ruler = cached.overview_ruler;
                tab.commit_diff_loading = false;
                Some(None)
            } else {
                tab.commit_diff_loading = true;
                Some(Some(Box::new(CommitFetchPlan {
                    repo: tab.repo.clone(),
                    canonical_root: tab.repo.root().to_path_buf(),
                    hash,
                    file_path,
                })))
            }
        }) else {
            return;
        };

        self.commit_file_gen = self.commit_file_gen.wrapping_add(1);
        let my_gen = self.commit_file_gen;
        let Some(fetch) = plan else {
            self.commit_inspector_change_idx = 0;
            cx.notify();
            self.prefetch_commit_file_neighbors(cx);
            return;
        };
        let CommitFetchPlan { repo, canonical_root, hash, file_path } = *fetch;
        cx.notify();
        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let hash_for_apply = hash.clone();
            let path_for_key = file_path.clone();
            let diffs = cx
                .background_executor()
                .spawn(async move {
                    repo.diff(&crate::git::DiffScope::Commit(hash), Some(&file_path), &diff_opts)
                        .unwrap_or_default()
                })
                .await;

            let _ = this.update(cx, |app, cx| {
                let diffs_rc = Rc::new(diffs);
                let ruler_rc = Rc::new(compute_diff_overview_ruler(diffs_rc.first()));
                let key =
                    CommitDiffKey { commit_hash: hash_for_apply.clone(), path: path_for_key, options: diff_opts };
                let mut applied = false;
                if let Some(tab) = app.tabs.iter_mut().find(|t| t.repo.root() == canonical_root.as_path()) {
                    tab.diff_cache.insert_commit(key, diffs_rc.clone(), ruler_rc.clone(), Instant::now());
                    if my_gen == app.commit_file_gen
                        && tab.selected_commit_hash.as_deref() == Some(hash_for_apply.as_str())
                    {
                        tab.selected_commit_overview_ruler = ruler_rc;
                        tab.selected_commit_diffs = diffs_rc;
                        tab.commit_diff_loading = false;
                        app.commit_inspector_change_idx = 0;
                        applied = true;
                        cx.notify();
                    }
                }
                if applied {
                    app.prefetch_commit_file_neighbors(cx);
                }
            });
        })
        .detach();
    }
}
