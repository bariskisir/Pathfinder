use crate::state::{ActiveModal, PathFinderApp, ToastKind};
use gpui_kit::{AsyncApp, Context, WeakEntity};
use pathfinder_git::{CloneOptions, GitRepository, SshLookupTarget};
use std::path::PathBuf;

impl PathFinderApp {
    /// Clones a remote or local Git repository off the UI thread and assigns it to `target_group`.
    pub fn clone_repository_into_group_async(
        &mut self,
        url: String,
        dest: PathBuf,
        opts: CloneOptions,
        target_group: Option<String>,
        cx: &mut Context<Self>,
    ) {
        if url.trim().is_empty() || dest.as_os_str().is_empty() {
            let msg = self.t("toast.fill_required_fields").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        }
        let runner = self.runner.clone();
        self.modal = ActiveModal::None;
        let busy = self.tf("busy.cloning_repo", &[("url", &url)]);
        self.begin_job(busy, cx);

        let url_for_bg = url.clone();
        let dest_for_bg = dest.clone();
        let opts_for_bg = opts.clone();

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let res = cx
                    .background_executor()
                    .spawn(async move {
                        GitRepository::clone_repo(&url_for_bg, &dest_for_bg, &opts_for_bg, runner)
                    })
                    .await;

                let _ = this.update(cx, |app, cx| {
                    app.end_job(cx);
                    match res {
                        Ok(repo) => {
                            let root = repo.root().to_path_buf();
                            if let Some(grp) = target_group
                                && !grp.trim().is_empty()
                            {
                                app.settings.register_repo(root.clone());
                                app.settings.assign_repo_group(&root, &grp);
                                app.persist_settings();
                            }
                            let _ = app.open_repository_path(root, cx);
                            let ok = app.t("toast.cloned_repo").to_string();
                            app.notify_toast(ToastKind::Success, ok, cx);
                        }
                        Err(e) => {
                            let retry_url = url.clone();
                            let handled = app.try_handle_ssh_host_key_error(
                                &e,
                                SshLookupTarget::Url(url),
                                None,
                                Box::new(move |app, cx| {
                                    app.clone_repository_into_group_async(
                                        retry_url,
                                        dest,
                                        opts,
                                        target_group,
                                        cx,
                                    );
                                }),
                                cx,
                            );
                            if !handled {
                                app.notify_toast(ToastKind::Error, e.to_string(), cx);
                            }
                        }
                    }
                });
            },
        )
        .detach();
    }

    /// Initializes a new Git repository off the UI thread and opens it automatically.
    pub fn init_repository_async(
        &mut self,
        dest: PathBuf,
        initial_branch: Option<String>,
        cx: &mut Context<Self>,
    ) {
        if dest.as_os_str().is_empty() {
            let msg = self.t("toast.fill_required_fields").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        }
        let runner = self.runner.clone();
        self.modal = ActiveModal::None;
        let busy = self.t("busy.initializing_repo").to_string();
        self.begin_job(busy, cx);

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let res =
                    cx.background_executor()
                        .spawn(async move {
                            GitRepository::init(&dest, initial_branch.as_deref(), runner)
                        })
                        .await;

                let _ = this.update(cx, |app, cx| {
                    app.end_job(cx);
                    match res {
                        Ok(repo) => {
                            let root = repo.root().to_path_buf();
                            let _ = app.open_repository_path(root, cx);
                            let ok = app.t("toast.initialized_repo").to_string();
                            app.notify_toast(ToastKind::Success, ok, cx);
                        }
                        Err(e) => app.notify_toast(ToastKind::Error, e.to_string(), cx),
                    }
                });
            },
        )
        .detach();
    }
}
