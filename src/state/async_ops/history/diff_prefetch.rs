use crate::git::DiffScope;
use crate::state::PathFinderApp;
use crate::state::diff_cache::{CommitDiffKey, DIFF_PREFETCH_RADIUS, WorkingTreeDiffKey, neighbor_indices};
use crate::state::repo_tab::compute_file_diff;
use crate::ui::views::overview_ruler::compute_diff_overview_ruler;
use gpui_kit::{AsyncApp, Context, WeakEntity};
use std::rc::Rc;
use std::time::Instant;

impl PathFinderApp {
    pub(crate) fn prefetch_working_tree_neighbors(&mut self, cx: &mut Context<Self>) {
        let diff_opts = self.diff_options();
        let auto_scope = self.settings.diff_scope_automatic;
        let Some((_, files, _)) = self.active_filtered_files(cx) else {
            return;
        };
        let now = Instant::now();
        let Some((repo, session, status_rev, requested_scope, allow_fallback, pending_paths)) =
            self.active_tab().and_then(|tab| {
                let active_path = tab.selected_files.first()?;
                let center = files.iter().position(|f| &f.path == active_path)?;
                let req_scope = if auto_scope { DiffScope::WorkingTreeVsIndex } else { tab.diff_scope.clone() };
                let fallback = !tab.diff_scope_explicit;
                let rev = tab.status_revision;
                let pending: Vec<String> = neighbor_indices(files.len(), center, DIFF_PREFETCH_RADIUS)
                    .into_iter()
                    .filter_map(|idx| {
                        let path = files.get(idx)?.path.clone();
                        let key = WorkingTreeDiffKey {
                            status_revision: rev,
                            path: path.clone(),
                            requested_scope: req_scope.clone(),
                            allow_fallback: fallback,
                            options: diff_opts,
                        };
                        (!tab.diff_cache.has_fresh_working_tree(&key, now)).then_some(path)
                    })
                    .collect();
                (!pending.is_empty())
                    .then(|| (tab.repo.clone(), tab.session_id, rev, req_scope, fallback, pending))
            })
        else {
            return;
        };

        self.wt_prefetch_gen = self.wt_prefetch_gen.wrapping_add(1);
        let my_gen = self.wt_prefetch_gen;

        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            for path in pending_paths {
                let should_continue = this
                    .read_with(cx, |app, _| {
                        if app.wt_prefetch_gen != my_gen {
                            return false;
                        }
                        app.tabs.iter().find(|t| t.session_id == session).is_some_and(|tab| {
                            if tab.status_revision != status_rev {
                                return false;
                            }
                            let key = WorkingTreeDiffKey {
                                status_revision: status_rev,
                                path: path.clone(),
                                requested_scope: requested_scope.clone(),
                                allow_fallback,
                                options: diff_opts,
                            };
                            !tab.diff_cache.has_fresh_working_tree(&key, Instant::now())
                        })
                    })
                    .unwrap_or(false);
                if !should_continue {
                    let still_same_gen =
                        this.read_with(cx, |app, _| app.wt_prefetch_gen == my_gen).unwrap_or(false);
                    if !still_same_gen {
                        break;
                    }
                    continue;
                }

                let repo_bg = repo.clone();
                let path_bg = path.clone();
                let scope_bg = requested_scope.clone();
                let (resolved_scope, diffs, eol) = cx
                    .background_executor()
                    .spawn(async move {
                        let eol = repo_bg.detect_file_eol(&path_bg);
                        let (scope, diffs) =
                            compute_file_diff(&repo_bg, Some(&path_bg), scope_bg, &diff_opts, allow_fallback);
                        (scope, diffs, eol)
                    })
                    .await;

                let key = WorkingTreeDiffKey {
                    status_revision: status_rev,
                    path,
                    requested_scope: requested_scope.clone(),
                    allow_fallback,
                    options: diff_opts,
                };
                let alive = this.update(cx, |app, _| {
                    if let Some(tab) = app.tabs.iter_mut().find(|t| t.session_id == session)
                        && tab.status_revision == status_rev
                    {
                        tab.diff_cache.insert_working_tree(
                            key,
                            resolved_scope,
                            Rc::new(diffs),
                            eol,
                            Instant::now(),
                        );
                    }
                });
                if alive.is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    pub(crate) fn prefetch_commit_file_neighbors(&mut self, cx: &mut Context<Self>) {
        let diff_opts = self.diff_options();
        let now = Instant::now();
        let Some((repo, canonical_root, hash, pending_paths)) = self.active_tab().and_then(|tab| {
            let hash = tab.selected_commit_hash.clone()?;
            let files = &tab.selected_commit_files;
            if files.len() <= 1 {
                return None;
            }
            let center = tab.selected_commit_file_idx.min(files.len() - 1);
            let pending: Vec<String> = neighbor_indices(files.len(), center, DIFF_PREFETCH_RADIUS)
                .into_iter()
                .filter_map(|idx| {
                    let path = files.get(idx)?.path.clone();
                    let key = CommitDiffKey { commit_hash: hash.clone(), path: path.clone(), options: diff_opts };
                    (!tab.diff_cache.has_fresh_commit(&key, now)).then_some(path)
                })
                .collect();
            (!pending.is_empty()).then(|| (tab.repo.clone(), tab.repo.root().to_path_buf(), hash, pending))
        }) else {
            return;
        };

        self.commit_prefetch_gen = self.commit_prefetch_gen.wrapping_add(1);
        let my_gen = self.commit_prefetch_gen;

        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            for path in pending_paths {
                let should_fetch = this
                    .read_with(cx, |app, _| {
                        if app.commit_prefetch_gen != my_gen {
                            return None;
                        }
                        let tab = app.tabs.iter().find(|t| t.repo.root() == canonical_root.as_path())?;
                        if tab.selected_commit_hash.as_deref() != Some(hash.as_str()) {
                            return None;
                        }
                        let key =
                            CommitDiffKey { commit_hash: hash.clone(), path: path.clone(), options: diff_opts };
                        Some(!tab.diff_cache.has_fresh_commit(&key, Instant::now()))
                    })
                    .ok()
                    .flatten();
                match should_fetch {
                    None => break,
                    Some(false) => continue,
                    Some(true) => {}
                }

                let repo_bg = repo.clone();
                let hash_bg = hash.clone();
                let path_bg = path.clone();
                let diffs = cx
                    .background_executor()
                    .spawn(async move {
                        repo_bg.diff(&DiffScope::Commit(hash_bg), Some(&path_bg), &diff_opts).unwrap_or_default()
                    })
                    .await;

                let ruler = Rc::new(compute_diff_overview_ruler(diffs.first()));
                let key = CommitDiffKey { commit_hash: hash.clone(), path, options: diff_opts };
                let alive = this.update(cx, |app, _| {
                    if let Some(tab) = app.tabs.iter_mut().find(|t| t.repo.root() == canonical_root.as_path()) {
                        tab.diff_cache.insert_commit(key, Rc::new(diffs), ruler, Instant::now());
                    }
                });
                if alive.is_err() {
                    break;
                }
            }
        })
        .detach();
    }
}
