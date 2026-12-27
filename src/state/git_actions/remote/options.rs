use crate::state::{ActiveModal, PathFinderApp};
use gpui_kit::{Context, Window};

impl PathFinderApp {
    pub(crate) fn default_remote(&self) -> Option<String> {
        let remotes = &self.active_tab()?.remotes;
        remotes.iter().find(|r| r.name == "origin").or_else(|| remotes.first()).map(|r| r.name.clone())
    }

    pub(crate) fn open_pull_options(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(tab) = self.active_tab() else {
            return;
        };
        let (remote, branch) = if tab.status.branch.upstream.is_some() {
            (String::new(), String::new())
        } else {
            (self.default_remote().unwrap_or_default(), tab.status.branch.head_name.clone().unwrap_or_default())
        };
        self.open_modal(
            ActiveModal::PullOptions {
                mode: self.default_pull_mode(),
                autostash: self.settings.pull_autostash,
                prune: self.settings.fetch_prune,
            },
            &[&remote, &branch],
            w,
            cx,
        );
    }

    pub(crate) fn open_push_to(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(tab) = self.active_tab() else {
            return;
        };
        let branch = tab.status.branch.head_name.clone().unwrap_or_default();
        let remote = self.default_remote().unwrap_or_else(|| "origin".into());
        self.open_modal(
            ActiveModal::PushTo { force_with_lease: false, push_tags: self.settings.push_all_tags },
            &[&remote, &branch],
            w,
            cx,
        );
    }
}
