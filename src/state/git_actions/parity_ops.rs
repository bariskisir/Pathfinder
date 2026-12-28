use crate::git::GitRepository;
use crate::state::{ActiveModal, PathFinderApp, SshRemoteHint, ToastKind};
use gpui_kit::{AsyncApp, Context, WeakEntity, Window};

impl PathFinderApp {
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
        let origin = self.active_session();
        let hash_bg = hash.clone();
        self.modal = ActiveModal::ModifyOrSplitCommit {
            hash: hash.clone(),
            short_hash,
            subject,
            split,
            is_published: None,
        };
        cx.notify();

        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let published =
                cx.background_executor().spawn(async move { repo.is_commit_published(&hash_bg) }).await;
            let _ = this.update(cx, |app, cx| {
                if app.active_session() == origin
                    && let ActiveModal::ModifyOrSplitCommit { hash: cur_hash, is_published, .. } = &mut app.modal
                    && *cur_hash == hash
                {
                    match published {
                        Ok(value) => *is_published = Some(value),
                        Err(err) => app.notify_toast(ToastKind::Error, err.to_string(), cx),
                    }
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn execute_modify_or_split_commit_async(&mut self, hash: String, split: bool, cx: &mut Context<Self>) {
        let allow = self.settings.allow_modifying_pushed_commits;
        if !allow
            && !matches!(&self.modal, ActiveModal::ModifyOrSplitCommit { hash: current, is_published: Some(false), .. } if current == &hash)
        {
            return;
        }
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
                repo.ensure_rewrite_allowed(&hash, allow)?;
                if split { repo.start_split_commit(&hash) } else { repo.start_modify_commit(&hash) }
            },
            cx,
        );
    }

    pub fn open_fetch_more_modal(&mut self, remote: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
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
        let Some(repo) = self.active_tab().map(|tab| tab.repo.clone()) else { return };
        let Some(origin) = self.active_session() else { return };
        let request = uuid::Uuid::new_v4();
        self.open_modal(
            ActiveModal::FetchMore {
                remote: resolved_remote.clone(),
                is_shallow: false,
                origin,
                request,
                branches: None,
            },
            &["50"],
            window,
            cx,
        );
        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let (shallow, missing) = cx
                .background_executor()
                .spawn(async move {
                    (repo.is_shallow_repo().unwrap_or(false), repo.missing_remote_branches(&resolved_remote))
                })
                .await;
            let _ = this.update(cx, |app, cx| {
                if app.active_session() == Some(origin)
                    && let ActiveModal::FetchMore { request: active, is_shallow, branches, .. } = &mut app.modal
                    && *active == request
                {
                    *is_shallow = shallow;
                    *branches = Some(missing.map_err(|err| err.to_string()));
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn fetch_missing_branch(&mut self, branch: String, cx: &mut Context<Self>) {
        let ActiveModal::FetchMore { remote, origin, branches: Some(Ok(names)), .. } = &self.modal else { return };
        if self.active_session() != Some(*origin) || !names.contains(&branch) {
            return;
        }
        let remote = remote.clone();
        self.modal = ActiveModal::None;
        let hint = SshRemoteHint::fetch(Some(remote.clone()));
        self.run_async_remote_git_op(
            self.t("busy.fetching").to_owned(),
            self.t("toast.fetched_all").to_owned(),
            hint,
            move |repo| repo.fetch_remote_branch(&remote, &branch),
            cx,
        );
    }

    pub fn fetch_deepen_async(&mut self, remote: Option<String>, deepen: u32, cx: &mut Context<Self>) {
        self.modal = ActiveModal::None;
        let busy = self.t("busy.fetching_depth").to_string();
        let ok = self.t("toast.depth_updated").to_string();
        let hint = SshRemoteHint::fetch(remote.clone());
        self.run_async_remote_git_op(busy, ok, hint, move |repo| repo.fetch_deepen(remote.as_deref(), deepen), cx);
    }

    pub fn fetch_unshallow_async(&mut self, remote: Option<String>, cx: &mut Context<Self>) {
        self.modal = ActiveModal::None;
        let busy = self.t("busy.fetching_depth").to_string();
        let ok = self.t("toast.depth_updated").to_string();
        let hint = SshRemoteHint::fetch(remote.clone());
        self.run_async_remote_git_op(busy, ok, hint, move |repo| repo.fetch_unshallow(remote.as_deref()), cx);
    }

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

    pub fn run_tool_output_query<F>(&mut self, title: String, busy: String, work: F, cx: &mut Context<Self>)
    where
        F: FnOnce(&GitRepository) -> crate::git::GitResult<String> + Send + 'static,
    {
        self.open_menu = None;
        self.context_menu = None;
        let Some(repo) = self.active_tab().map(|t| t.repo.clone()) else {
            return;
        };
        self.begin_job(busy, cx);
        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let res = cx.background_executor().spawn(async move { work(&repo) }).await;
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
        })
        .detach();
    }

    pub(crate) fn open_gc_dialog(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        self.dismiss_popups();
        if self.active_tab().is_some() {
            self.modal = ActiveModal::GarbageCollection { aggressive: false, prune_now: false };
            cx.notify();
        }
    }

    pub fn run_gc_async(&mut self, aggressive: bool, prune_now: bool, cx: &mut Context<Self>) {
        self.modal = ActiveModal::None;
        let title = self.t("dialog.gc_title").to_string();
        let busy =
            if aggressive { self.t("busy.gc_aggressive").to_string() } else { self.t("busy.gc").to_string() };
        self.run_tool_output_query(
            title,
            busy,
            move |repo| {
                let mut out = if aggressive { repo.gc_aggressive()? } else { repo.gc()? };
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

    pub fn compare_commit_with_head(&mut self, hash: String, cx: &mut Context<Self>) {
        self.run_compare_refs(hash, "HEAD".to_string(), cx);
    }

    pub fn compare_selected_commits_pair(&mut self, hashes: Vec<String>, cx: &mut Context<Self>) {
        let ordered = self.order_selected_commits_chronological(&hashes);
        if ordered.len() >= 2 {
            self.run_compare_refs(ordered[0].clone(), ordered[1].clone(), cx);
        }
    }
}
