use crate::foundation::Perspective;
use crate::state::{ActiveModal, FocusedPane, PathFinderApp, RightLowerTab};
use gpui_kit::{Context, Window};

pub(crate) struct SelectedCommitSummary {
    pub(crate) hash: String,
    pub(crate) short_hash: String,
    pub(crate) subject: String,
    pub(crate) selected_hashes: Vec<String>,
}

impl PathFinderApp {
    pub(crate) fn commit_web_url(&self, hash: &str) -> Option<String> {
        let tab = self.active_tab()?;
        let upstream =
            tab.status.branch.upstream.as_deref().and_then(|u| u.split_once('/')).map(|(remote, _)| remote);
        let remote = tab
            .remotes
            .iter()
            .find(|r| Some(r.name.as_str()) == upstream)
            .or_else(|| tab.remotes.iter().find(|r| r.name == "origin"))
            .or_else(|| tab.remotes.first())?;
        crate::git::parse_remote_url(&remote.fetch_url)?.commit_url(hash)
    }

    pub(crate) fn copy_commit_link(&mut self, hash: &str, cx: &mut Context<Self>) {
        if let Some(url) = self.commit_web_url(hash) {
            cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(url));
            self.notify_toast(crate::state::ToastKind::Info, self.t("toast.copied_short").to_owned(), cx);
        }
    }

    pub(crate) fn selected_commit_summary(&self) -> Option<SelectedCommitSummary> {
        let tab = self.active_tab()?;
        let hash = tab.selected_commit_hash.clone().or_else(|| tab.selected_commit_hashes.first().cloned())?;
        let short_hash = crate::foundation::truncate_chars(&hash, 7).to_string();
        let subject = tab
            .journal
            .iter()
            .map(|r| &r.commit)
            .chain(tab.log_commits.iter())
            .chain(tab.log_graph.iter().map(|r| &r.commit))
            .find(|c| c.hash == hash)
            .map(|c| c.subject.clone())
            .unwrap_or_else(|| short_hash.clone());
        Some(SelectedCommitSummary {
            hash,
            short_hash,
            subject,
            selected_hashes: tab.selected_commit_hashes.clone(),
        })
    }

    pub(in crate::state) fn is_commit_focus_context(&self) -> bool {
        match self.focused_pane {
            FocusedPane::LogGraph
            | FocusedPane::WorkflowGraph
            | FocusedPane::CommitFiles
            | FocusedPane::CommitDiff => true,
            FocusedPane::Journal => self.active_tab().is_some_and(|t| t.right_lower_tab == RightLowerTab::Journal),
            FocusedPane::Commit
            | FocusedPane::Output
            | FocusedPane::Repositories
            | FocusedPane::Branches
            | FocusedPane::Files
            | FocusedPane::Changes => false,
        }
    }

    pub fn shortcut_rename_or_edit_selected(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.dismiss_popups();

        match self.focused_pane {
            FocusedPane::Journal => {
                let on_stashes = self.active_tab().is_some_and(|t| t.right_lower_tab == RightLowerTab::Stashes);
                if on_stashes {
                    if let Some((selector, msg)) = self.active_tab().and_then(|tab| {
                        tab.previewing_stash
                            .as_deref()
                            .and_then(|sel| tab.stashes.iter().find(|s| s.selector == sel))
                            .or_else(|| tab.stashes.first())
                            .map(|s| (s.selector.clone(), s.message.clone()))
                    }) {
                        self.open_modal(ActiveModal::RenameStash { selector }, &[&msg], window, cx);
                    }
                    return;
                }
                if let Some(c) = self.selected_commit_summary() {
                    self.open_edit_commit_message_modal(c.hash, c.short_hash, window, cx);
                }
            }
            FocusedPane::LogGraph
            | FocusedPane::WorkflowGraph
            | FocusedPane::CommitFiles
            | FocusedPane::CommitDiff => {
                if let Some(c) = self.selected_commit_summary() {
                    self.open_edit_commit_message_modal(c.hash, c.short_hash, window, cx);
                }
            }
            FocusedPane::Files | FocusedPane::Changes => {
                if let Some(path) = self.active_tab().and_then(|t| t.selected_files.first().cloned()) {
                    self.open_modal(ActiveModal::RenameFile { path: path.clone() }, &[&path], window, cx);
                } else if let Some(c) = self.selected_commit_summary() {
                    self.open_edit_commit_message_modal(c.hash, c.short_hash, window, cx);
                }
            }
            FocusedPane::Branches => {
                if let Some(br) = self.active_tab().and_then(|t| {
                    t.selected_branch
                        .clone()
                        .filter(|name| !t.branches.iter().any(|b| &b.name == name && b.is_remote))
                        .or_else(|| t.status.branch.head_name.clone())
                }) {
                    self.open_modal(ActiveModal::RenameBranch { old_name: br.clone() }, &[&br], window, cx);
                }
            }
            FocusedPane::Commit | FocusedPane::Output => {}
            FocusedPane::Repositories => {
                if let Some(path) = self
                    .selected_repo_path
                    .clone()
                    .or_else(|| self.active_tab().map(|t| t.repo.root().to_path_buf()))
                {
                    let cur_name = self
                        .settings
                        .recent_repos
                        .iter()
                        .find(|r| r.path == path)
                        .map(|r| r.name.clone())
                        .unwrap_or_else(|| {
                            path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
                        });
                    self.open_modal(ActiveModal::RenameRepo { path }, &[&cur_name], window, cx);
                }
            }
        }
    }

    pub fn shortcut_open_log(&mut self, cx: &mut Context<Self>) {
        self.dismiss_popups();
        if self.is_commit_focus_context()
            && let Some(c) = self.selected_commit_summary()
        {
            self.reveal_commit_in_log(c.hash, cx);
            return;
        }
        self.set_perspective(Perspective::LogGraph, cx);
    }
}
