use crate::state::{ActiveModal, PathFinderApp, SshRemoteHint, ToastKind};
use gpui_kit::{AsyncApp, Context, WeakEntity, Window};
use pathfinder_git::GitRepository;

impl PathFinderApp {
    /// Probes whether `rev` has already been pushed to a remote branch, then opens
    /// `ActiveModal::ModifyOrSplitCommit`.
    pub fn open_modify_or_split_commit_modal(
        &mut self,
        hash: String,
        short_hash: String,
        subject: String,
        split: bool,
        cx: &mut Context<Self>,
    ) {
        self.open_menu = None;
        self.context_menu = None;
        let Some(repo) = self.active_tab().map(|t| t.repo.clone()) else {
            return;
        };
        let hash_bg = hash.clone();
        self.modal = ActiveModal::ModifyOrSplitCommit {
            hash: hash.clone(),
            short_hash,
            subject,
            split,
            is_published: false,
        };
        cx.notify();

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let published = cx
                    .background_executor()
                    .spawn(async move { repo.is_commit_published(&hash_bg).unwrap_or(false) })
                    .await;
                let _ = this.update(cx, |app, cx| {
                    if published
                        && let ActiveModal::ModifyOrSplitCommit {
                            hash: cur_hash,
                            is_published,
                            ..
                        } = &mut app.modal
                        && *cur_hash == hash
                    {
                        *is_published = true;
                        cx.notify();
                    }
                });
            },
        )
        .detach();
    }

    /// Starts an interactive rebase pausing at `hash` (`modify`) or resetting `HEAD^` (`split`).
    pub fn execute_modify_or_split_commit_async(
        &mut self,
        hash: String,
        split: bool,
        cx: &mut Context<Self>,
    ) {
        self.modal = ActiveModal::None;
        let busy = if split {
            self.t("busy.splitting_commit").to_string()
        } else {
            self.t("busy.modifying_commit").to_string()
        };
        let ok = if split {
            self.t("toast.split_commit_started").to_string()
        } else {
            self.t("toast.modify_commit_started").to_string()
        };
        self.run_async_git_op(
            busy,
            ok,
            move |repo| {
                if split {
                    repo.start_split_commit(&hash)
                } else {
                    repo.start_modify_commit(&hash)
                }
            },
            cx,
        );
    }

    /// Probes shallow status and opens `ActiveModal::FetchMore`.
    pub fn open_fetch_more_modal(
        &mut self,
        remote: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_menu = None;
        self.context_menu = None;
        let resolved_remote = remote.unwrap_or_else(|| {
            self.active_tab()
                .and_then(|tab| {
                    tab.remotes
                        .iter()
                        .find(|r| r.name == "origin")
                        .or_else(|| tab.remotes.first())
                        .map(|r| r.name.clone())
                })
                .unwrap_or_else(|| "origin".to_string())
        });
        let repo = self.active_tab().map(|t| t.repo.clone());
        let rem_match = resolved_remote.clone();
        self.open_modal_with_defaults(
            ActiveModal::FetchMore {
                remote: resolved_remote,
                is_shallow: false,
            },
            ("Deepen by commits", "50"),
            ("", ""),
            ("", ""),
            window,
            cx,
        );

        if let Some(repo) = repo {
            cx.spawn(
                async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                    let shallow = cx
                        .background_executor()
                        .spawn(async move { repo.is_shallow_repo().unwrap_or(false) })
                        .await;
                    let _ = this.update(cx, |app, cx| {
                        if let ActiveModal::FetchMore { remote, is_shallow } = &mut app.modal
                            && *remote == rem_match
                        {
                            *is_shallow = shallow;
                            cx.notify();
                        }
                    });
                },
            )
            .detach();
        }
    }

    /// Deepens a shallow clone by `deepen` additional commits (`git fetch --deepen=N`).
    pub fn fetch_deepen_async(
        &mut self,
        remote: Option<String>,
        deepen: u32,
        cx: &mut Context<Self>,
    ) {
        self.modal = ActiveModal::None;
        let busy = self.t("busy.fetching_depth").to_string();
        let ok = self.t("toast.depth_updated").to_string();
        let hint = SshRemoteHint::fetch(remote.clone());
        self.run_async_remote_git_op(
            busy,
            ok,
            hint,
            move |repo| repo.fetch_deepen(remote.as_deref(), deepen),
            cx,
        );
    }

    /// Unshallows the active repository (`git fetch --unshallow`).
    pub fn fetch_unshallow_async(&mut self, remote: Option<String>, cx: &mut Context<Self>) {
        self.modal = ActiveModal::None;
        let busy = self.t("busy.fetching_depth").to_string();
        let ok = self.t("toast.depth_updated").to_string();
        let hint = SshRemoteHint::fetch(remote.clone());
        self.run_async_remote_git_op(
            busy,
            ok,
            hint,
            move |repo| repo.fetch_unshallow(remote.as_deref()),
            cx,
        );
    }

    /// Sets or clears the POSIX executable permission bit on selected files.
    pub fn set_executable_flag_selected(&mut self, executable: bool, cx: &mut Context<Self>) {
        self.open_menu = None;
        self.context_menu = None;
        let paths = self.selected_files_or_warn(cx);
        if paths.is_empty() {
            return;
        }
        let busy = self.t("busy.updating_index_flags").to_string();
        let ok = if executable {
            self.t("toast.exec_bit_set").to_string()
        } else {
            self.t("toast.exec_bit_cleared").to_string()
        };
        self.run_async_git_op(
            busy,
            ok,
            move |repo| {
                for p in &paths {
                    repo.set_executable_flag(p, executable)?;
                }
                Ok(())
            },
            cx,
        );
    }

    /// Runs a read-only diagnostic/maintenance command off the UI thread and displays its output
    /// inside `ActiveModal::ToolOutput`.
    pub fn run_tool_output_query<F>(
        &mut self,
        title: String,
        busy: String,
        work: F,
        cx: &mut Context<Self>,
    ) where
        F: FnOnce(&GitRepository) -> pathfinder_git::GitResult<String> + Send + 'static,
    {
        self.open_menu = None;
        self.context_menu = None;
        let Some(repo) = self.active_tab().map(|t| t.repo.clone()) else {
            return;
        };
        self.begin_job(busy, cx);
        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let res = cx
                    .background_executor()
                    .spawn(async move { work(&repo) })
                    .await;
                let _ = this.update(cx, |app, cx| {
                    app.end_job(cx);
                    match res {
                        Ok(content) => {
                            app.modal = ActiveModal::ToolOutput { title, content };
                            cx.notify();
                        }
                        Err(e) => app.notify_toast(ToastKind::Error, e.to_string(), cx),
                    }
                });
            },
        )
        .detach();
    }

    /// Runs Garbage Collection (`gc` or `gc --aggressive`, plus optional `prune`) and opens output.
    pub fn run_gc_async(&mut self, aggressive: bool, prune_now: bool, cx: &mut Context<Self>) {
        self.modal = ActiveModal::None;
        let title = self.t("dialog.gc_title").to_string();
        let busy = if aggressive {
            self.t("busy.gc_aggressive").to_string()
        } else {
            self.t("busy.gc").to_string()
        };
        self.run_tool_output_query(
            title,
            busy,
            move |repo| {
                let mut out = if aggressive {
                    repo.gc_aggressive()?
                } else {
                    repo.gc()?
                };
                if prune_now {
                    let prune_out = repo.prune()?;
                    if !prune_out.trim().is_empty() {
                        if !out.is_empty() {
                            out.push('\n');
                        }
                        out.push_str(&prune_out);
                    }
                }
                if out.trim().is_empty() {
                    out = "git gc completed successfully.".to_string();
                }
                Ok(out)
            },
            cx,
        );
    }

    /// Compares the first selected commit against `HEAD`.
    pub fn compare_commit_with_head(&mut self, hash: String, cx: &mut Context<Self>) {
        self.run_compare_refs(hash, "HEAD".to_string(), cx);
    }

    /// Compares the two selected commits in chronological order (`oldest..newest`).
    pub fn compare_selected_commits_pair(&mut self, hashes: Vec<String>, cx: &mut Context<Self>) {
        let ordered = self.order_selected_commits_chronological(&hashes);
        if ordered.len() >= 2 {
            self.run_compare_refs(ordered[0].clone(), ordered[1].clone(), cx);
        }
    }
}
