use crate::git::{GitRepository, GitResult, GraphRow, LogQuery, compute_commit_graph};
use crate::state::{ActiveModal, PathFinderApp};
use gpui_kit::{AsyncApp, Context, WeakEntity};
use std::sync::Arc;

pub(super) const PAGE_SIZE: usize = 500;

fn revisions(repo: GitRepository, target: String, tips: bool, limit: usize) -> GitResult<(Vec<GraphRow>, bool)> {
    let mut commits = if tips {
        repo.branch_tips()?
    } else {
        repo.log(&LogQuery { max_count: limit + 1, all_refs: true, ..Default::default() })?
    };
    let more = !tips && commits.len() > limit;
    if more {
        commits.truncate(limit);
    }
    if !target.is_empty() && !commits.iter().any(|c| c.hash == target || c.refs.iter().any(|r| r.name == target)) {
        let specific = repo.log(&LogQuery {
            max_count: 1,
            extra_refs: vec!["--end-of-options".into(), target],
            ..Default::default()
        })?;
        if let Some(commit) = specific.into_iter().next()
            && !commits.iter().any(|c| c.hash == commit.hash)
        {
            commits.insert(0, commit);
        }
    }
    Ok((compute_commit_graph(commits), more))
}

impl PathFinderApp {
    pub(crate) fn load_more_revisions(&mut self, cx: &mut Context<Self>) {
        if let ActiveModal::Integration(picker) = &mut self.modal
            && picker.has_more
            && !picker.loading
        {
            picker.limit += PAGE_SIZE;
            self.load_revisions(cx);
        }
    }

    pub(super) fn load_revisions(&mut self, cx: &mut Context<Self>) {
        let Some(repo) = self.active_tab().map(|tab| tab.repo.clone()) else { return };
        let ActiveModal::Integration(picker) = &mut self.modal else { return };
        picker.loading = true;
        picker.error = None;
        picker.request = Arc::new(());
        let request = picker.request.clone();
        let tips = picker.branches_only;
        let limit = picker.limit;
        let target = picker.requested.clone();
        cx.notify();
        cx.spawn(async move |this: WeakEntity<PathFinderApp>, cx: &mut AsyncApp| {
            let result = cx.background_executor().spawn(async move { revisions(repo, target, tips, limit) }).await;
            let _ = this.update(cx, |app, cx| {
                let ActiveModal::Integration(picker) = &mut app.modal else { return };
                if !Arc::ptr_eq(&picker.request, &request) {
                    return;
                }
                picker.loading = false;
                match result {
                    Ok((rows, more)) => {
                        picker.has_more = more;
                        picker.replace_rows(rows);
                        app.filter_revisions(cx);
                    }
                    Err(e) => {
                        picker.error = Some(e.to_string());
                        cx.notify();
                    }
                }
            });
        })
        .detach();
    }
}
