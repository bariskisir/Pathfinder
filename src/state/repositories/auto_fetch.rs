use crate::state::PathFinderApp;
use gpui_kit::{AsyncApp, Context, WeakEntity};
use std::time::{Duration, Instant};

impl PathFinderApp {
    pub fn start_inactive_auto_fetch_loop(&mut self, cx: &mut Context<Self>) {
        self.auto_fetch_task = Some(cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let mut last = Instant::now();
            loop {
                cx.background_executor().timer(Duration::from_secs(5)).await;
                let batch = this.update(cx, |app, _| {
                    let secs = app.settings.auto_fetch_interval_secs;
                    if secs == 0 {
                        last = Instant::now();
                        return None;
                    }
                    if last.elapsed() < Duration::from_secs(secs)
                        || app.active_jobs > 0
                        || (!app.settings.refresh_in_background && !app.main_window_active)
                    {
                        return None;
                    }
                    let tab = app.active_tab()?;
                    last = Instant::now();
                    let repo = tab.repo.clone();
                    let mut paths = Vec::new();
                    if app.settings.auto_fetch_inactive_repositories {
                        paths.extend(
                            app.settings
                                .recent_repos
                                .iter()
                                .filter(|r| r.path != repo.root())
                                .map(|r| r.path.clone()),
                        );
                    }
                    let opts = crate::git::FetchOptions {
                        all: true,
                        prune: app.settings.fetch_prune,
                        tags: app.settings.fetch_tags,
                        remote: None,
                    };
                    Some((repo, tab.session_id, paths, app.runner.clone(), opts))
                });
                let Ok(work) = batch else {
                    break;
                };
                if let Some((repo, session, paths, runner, opts)) = work {
                    let ok = cx
                        .background_executor()
                        .spawn(async move {
                            let ok = repo.fetch(&opts).is_ok();
                            for path in paths {
                                if let Ok(inactive) = crate::git::GitRepository::open(path, runner.clone()) {
                                    let _ = inactive.fetch(&opts);
                                }
                            }
                            ok
                        })
                        .await;
                    if ok {
                        let _ = this.update(cx, |app, cx| {
                            if app.active_session() == Some(session) && app.active_jobs == 0 {
                                app.refresh_active_repo_with_recount(false, cx);
                            }
                        });
                    }
                }
            }
        }));
    }
}
