use crate::state::{PathFinderApp, SshRemoteHint, ToastKind};
use gpui_kit::{AsyncApp, Context, WeakEntity};
use pathfinder_git::{FetchOptions, PullMode, PullOptions};

impl PathFinderApp {
    pub fn fetch_all(&mut self, cx: &mut Context<Self>) {
        self.open_menu = None;
        let prune = self.settings.fetch_prune;
        let tags = self.settings.fetch_tags;
        self.run_async_remote_git_op(
            self.t("busy.fetching").to_string(),
            self.t("toast.fetched_all").to_string(),
            SshRemoteHint::fetch(None),
            move |repo| {
                repo.fetch(&FetchOptions {
                    all: true,
                    prune,
                    tags,
                    ..Default::default()
                })
            },
            cx,
        );
    }

    pub fn fetch_all_open_repos(&mut self, cx: &mut Context<Self>) {
        self.open_menu = None;
        let repos: Vec<_> = self.tabs.iter().map(|t| t.repo.clone()).collect();
        if repos.is_empty() {
            return;
        }
        let count_s = repos.len().to_string();
        let busy = self.tf("busy.fetching_open_repos", &[("count", &count_s)]);
        self.begin_job(busy, cx);

        cx.spawn(
            async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
                let (ok_count, fail_count) = cx
                    .background_executor()
                    .spawn(async move {
                        let mut ok_count = 0usize;
                        let mut fail_count = 0usize;
                        for repo in repos {
                            match repo.fetch(&FetchOptions {
                                all: true,
                                prune: true,
                                tags: true,
                                ..Default::default()
                            }) {
                                Ok(()) => ok_count += 1,
                                Err(_) => fail_count += 1,
                            }
                        }
                        (ok_count, fail_count)
                    })
                    .await;

                let _ = this.update(cx, |app, cx| {
                    app.end_job(cx);
                    app.refresh_active_repo(cx);
                    let kind = if fail_count == 0 {
                        ToastKind::Success
                    } else {
                        ToastKind::Warning
                    };
                    let ok_s = ok_count.to_string();
                    let fail_s = fail_count.to_string();
                    let msg = app.tf(
                        "toast.batch_fetch_result",
                        &[("ok", &ok_s), ("fail", &fail_s)],
                    );
                    app.notify_toast(kind, msg, cx);
                });
            },
        )
        .detach();
    }

    pub fn pull_default(&mut self, mode: Option<PullMode>, cx: &mut Context<Self>) {
        self.open_menu = None;
        let resolved_mode = mode.or_else(|| Some(self.default_pull_mode()));
        let autostash = self.settings.pull_autostash;
        let prune = self.settings.fetch_prune;
        self.run_async_remote_git_op(
            self.t("busy.pulling").to_string(),
            self.t("toast.pulled").to_string(),
            SshRemoteHint::fetch(None),
            move |repo| {
                repo.pull(&PullOptions {
                    mode: resolved_mode,
                    autostash,
                    prune,
                    ..Default::default()
                })
            },
            cx,
        );
    }

    pub fn fetch_with_options(
        &mut self,
        remote: Option<String>,
        all: bool,
        prune: bool,
        tags: bool,
        cx: &mut Context<Self>,
    ) {
        self.open_menu = None;
        let busy = self.t("busy.fetching").to_string();
        let ok = self.t("toast.fetched_all").to_string();
        let ssh_remote = (!all).then(|| remote.clone()).flatten();
        self.run_async_remote_git_op(
            busy,
            ok,
            SshRemoteHint::fetch(ssh_remote),
            move |repo| {
                repo.fetch(&FetchOptions {
                    remote: remote.clone(),
                    all,
                    prune,
                    tags,
                })
            },
            cx,
        );
    }

    pub fn pull_with_options(
        &mut self,
        remote: Option<String>,
        branch: Option<String>,
        mode: PullMode,
        autostash: bool,
        prune: bool,
        cx: &mut Context<Self>,
    ) {
        self.open_menu = None;
        let busy = self.t("busy.pulling").to_string();
        let ok = self.t("toast.pulled").to_string();
        let ssh_remote = remote.clone();
        self.run_async_remote_git_op(
            busy,
            ok,
            SshRemoteHint::fetch(ssh_remote),
            move |repo| {
                repo.pull(&PullOptions {
                    remote: remote.clone(),
                    branch: branch.clone(),
                    mode: Some(mode),
                    autostash,
                    prune,
                })
            },
            cx,
        );
    }
}
