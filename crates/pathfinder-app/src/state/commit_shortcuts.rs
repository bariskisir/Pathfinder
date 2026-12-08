//! Keyboard shortcut handlers for commit actions and context-sensitive `F2` rename/edit.

use crate::state::{ActiveModal, FocusedPane, PathFinderApp, RightLowerTab, ToastKind};
use gpui_kit::{Context, Window};
use pathfinder_core::Perspective;
use pathfinder_git::{MergeMode, ResetMode};

pub(crate) struct SelectedCommitSummary {
    pub(crate) hash: String,
    pub(crate) short_hash: String,
    pub(crate) subject: String,
    pub(crate) selected_hashes: Vec<String>,
    pub(crate) is_on_current_journal: bool,
}

impl PathFinderApp {
    /// Returns metadata for the currently selected commit (and multi-selection set), if any.
    pub(crate) fn selected_commit_summary(&self) -> Option<SelectedCommitSummary> {
        let tab = self.active_tab()?;
        let hash = tab
            .selected_commit_hash
            .clone()
            .or_else(|| tab.selected_commit_hashes.first().cloned())?;
        let short_hash = pathfinder_core::truncate_chars(&hash, 7).to_string();
        let subject = tab
            .journal
            .iter()
            .map(|r| &r.commit)
            .chain(tab.log_commits.iter())
            .chain(tab.log_graph.iter().map(|r| &r.commit))
            .find(|c| c.hash == hash)
            .map(|c| c.subject.clone())
            .unwrap_or_else(|| short_hash.clone());
        let is_on_current_journal = tab.journal.iter().any(|r| r.commit.hash == hash);
        Some(SelectedCommitSummary {
            hash,
            short_hash,
            subject,
            selected_hashes: tab.selected_commit_hashes.clone(),
            is_on_current_journal,
        })
    }

    fn is_commit_focus_context(&self) -> bool {
        match self.focused_pane {
            FocusedPane::LogGraph
            | FocusedPane::WorkflowGraph
            | FocusedPane::CommitFiles
            | FocusedPane::CommitDiff => true,
            FocusedPane::Journal => self
                .active_tab()
                .is_some_and(|t| t.right_lower_tab == RightLowerTab::Journal),
            FocusedPane::Repositories
            | FocusedPane::Branches
            | FocusedPane::Files
            | FocusedPane::Changes => false,
        }
    }

    /// Context-sensitive `F2` handler:
    /// - On a commit (Journal / Log / Workflow) -> Edit Commit Message (`open_edit_commit_message_modal`)
    /// - On Stashes tab -> Rename Stash
    /// - On Files / Changes -> Rename File
    /// - On Branches -> Rename Local Branch
    /// - On Repositories -> Rename Repository
    pub fn shortcut_rename_or_edit_selected(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_menu = None;
        self.context_menu = None;

        match self.focused_pane {
            FocusedPane::Journal => {
                let on_stashes = self
                    .active_tab()
                    .is_some_and(|t| t.right_lower_tab == RightLowerTab::Stashes);
                if on_stashes {
                    if let Some((selector, msg)) = self.active_tab().and_then(|tab| {
                        tab.previewing_stash
                            .as_deref()
                            .and_then(|sel| tab.stashes.iter().find(|s| s.selector == sel))
                            .or_else(|| tab.stashes.first())
                            .map(|s| (s.selector.clone(), s.message.clone()))
                    }) {
                        self.open_modal_with_defaults(
                            ActiveModal::RenameStash { selector },
                            ("New stash message", &msg),
                            ("", ""),
                            ("", ""),
                            window,
                            cx,
                        );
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
                if let Some(path) = self
                    .active_tab()
                    .and_then(|t| t.selected_files.first().cloned())
                {
                    self.open_modal_with_defaults(
                        ActiveModal::RenameFile { path: path.clone() },
                        ("New relative path", &path),
                        ("", ""),
                        ("", ""),
                        window,
                        cx,
                    );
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
                    self.open_modal_with_defaults(
                        ActiveModal::RenameBranch {
                            old_name: br.clone(),
                        },
                        ("New name", &br),
                        ("", ""),
                        ("", ""),
                        window,
                        cx,
                    );
                }
            }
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
                            path.file_name()
                                .map(|n| n.to_string_lossy().into_owned())
                                .unwrap_or_default()
                        });
                    self.open_modal_with_defaults(
                        ActiveModal::RenameRepo { path },
                        ("Repository display name", &cur_name),
                        ("", ""),
                        ("", ""),
                        window,
                        cx,
                    );
                }
            }
        }
    }

    /// `Ctrl+L`: Reveals the currently selected commit in Log Graph when a commit is focused,
    /// otherwise switches to the Log Graph perspective.
    pub fn shortcut_open_log(&mut self, cx: &mut Context<Self>) {
        self.open_menu = None;
        self.context_menu = None;
        if self.is_commit_focus_context()
            && let Some(c) = self.selected_commit_summary()
        {
            self.reveal_commit_in_log(c.hash, cx);
            return;
        }
        self.set_perspective(Perspective::LogGraph, cx);
    }

    /// `Ctrl+M`: Opens Merge dialog pre-filled with the selected commit or branch.
    pub fn shortcut_open_merge(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_menu = None;
        self.context_menu = None;
        let default_ref = if self.is_commit_focus_context() {
            self.selected_commit_summary()
                .filter(|c| !c.is_on_current_journal)
                .map(|c| c.hash)
        } else {
            self.active_tab().and_then(|t| t.selected_branch.clone())
        }
        .unwrap_or_default();
        self.open_modal_with_defaults(
            ActiveModal::MergeBranch {
                mode: MergeMode::Default,
                no_commit: false,
            },
            ("Branch", &default_ref),
            ("", ""),
            ("", ""),
            window,
            cx,
        );
    }

    /// `Ctrl+Shift+M`: Cherry-picks selected commit(s).
    pub fn shortcut_cherry_pick_selected(&mut self, cx: &mut Context<Self>) {
        self.open_menu = None;
        self.context_menu = None;
        let Some(c) = self.selected_commit_summary() else {
            let msg = self.t("toast.select_commit_first").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        };
        if c.selected_hashes.len() >= 2 {
            self.cherry_pick_commits_async(c.selected_hashes, cx);
        } else {
            self.modal = ActiveModal::CherryPickOptions {
                hash: c.hash,
                subject: c.subject,
                no_commit: false,
                append_sha: false,
            };
            cx.notify();
        }
    }

    /// `Ctrl+Alt+M`: Reverts selected commit(s).
    pub fn shortcut_revert_selected(&mut self, cx: &mut Context<Self>) {
        self.open_menu = None;
        self.context_menu = None;
        let Some(c) = self.selected_commit_summary() else {
            let msg = self.t("toast.select_commit_first").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        };
        if c.selected_hashes.len() >= 2 {
            self.revert_commits_async(c.selected_hashes, cx);
        } else {
            self.modal = ActiveModal::RevertOptions {
                hash: c.hash,
                subject: c.subject,
                no_commit: false,
            };
            cx.notify();
        }
    }

    /// `Ctrl+D`: Opens Rebase dialog pre-filled with the selected commit or branch.
    pub fn shortcut_open_rebase(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_menu = None;
        self.context_menu = None;
        let default_onto = if self.is_commit_focus_context() {
            self.selected_commit_summary()
                .filter(|c| !c.is_on_current_journal)
                .map(|c| c.hash)
        } else {
            self.active_tab().and_then(|t| t.selected_branch.clone())
        }
        .unwrap_or_else(|| "main".to_string());
        self.open_modal_with_defaults(
            ActiveModal::RebaseBranch {
                autostash: true,
                rebase_merges: false,
            },
            ("Onto", &default_onto),
            ("Upstream", ""),
            ("", ""),
            window,
            cx,
        );
    }

    /// `Ctrl+J`: Squashes the multi-selected commits (or selected commit into parent).
    pub fn shortcut_squash_selected(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_menu = None;
        self.context_menu = None;
        let Some(c) = self.selected_commit_summary() else {
            let msg = self.t("toast.select_commit_first").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        };
        if c.selected_hashes.len() >= 2 {
            self.open_squash_selected_commits_modal(c.selected_hashes, window, cx);
        } else {
            self.open_squash_commit_modal(c.hash, c.short_hash, false, window, cx);
        }
    }

    /// `F7`: Opens Add Branch dialog starting from the selected commit (or `HEAD`).
    pub fn shortcut_add_branch(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_menu = None;
        self.context_menu = None;
        let start = if self.is_commit_focus_context() {
            self.selected_commit_summary().map(|c| c.hash)
        } else {
            None
        }
        .unwrap_or_else(|| "HEAD".to_string());
        self.open_modal_with_defaults(
            ActiveModal::CreateBranch,
            ("Name", ""),
            ("Start", &start),
            ("", ""),
            window,
            cx,
        );
    }

    /// `Shift+F7`: Opens Add Tag dialog targeting the selected commit (or `HEAD`).
    pub fn shortcut_add_tag(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_menu = None;
        self.context_menu = None;
        let target = if self.is_commit_focus_context() {
            self.selected_commit_summary().map(|c| c.hash)
        } else {
            None
        };
        let target_str = target.as_deref().unwrap_or("HEAD").to_string();
        self.open_modal_with_defaults(
            ActiveModal::CreateTag {
                target,
                annotated: true,
                gpg_sign: false,
            },
            ("Tag", "v0.1.0"),
            ("Message", ""),
            ("Target", &target_str),
            window,
            cx,
        );
    }

    /// `Ctrl+R`: Opens Reset confirmation for the selected commit (or `HEAD`).
    pub fn shortcut_reset_selected(&mut self, cx: &mut Context<Self>) {
        self.open_menu = None;
        self.context_menu = None;
        if self.is_commit_focus_context()
            && let Some(c) = self.selected_commit_summary()
        {
            self.confirm_reset_commit(c.hash, c.short_hash, cx);
            return;
        }
        let (hash, short) = self
            .active_tab()
            .and_then(|tab| tab.status.branch.oid.clone())
            .map(|oid| {
                let s = pathfinder_core::truncate_chars(&oid, 8).to_string();
                (oid, s)
            })
            .unwrap_or_else(|| ("HEAD".to_string(), "HEAD".to_string()));
        self.confirm_reset_commit(hash, short, cx);
    }

    /// `Ctrl+Shift+R`: Opens Reset Advanced dialog for the selected commit (or `HEAD`).
    pub fn shortcut_reset_advanced_selected(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_menu = None;
        self.context_menu = None;
        let target = if self.is_commit_focus_context() {
            self.selected_commit_summary().map(|c| c.hash)
        } else {
            None
        }
        .unwrap_or_else(|| "HEAD".to_string());
        self.open_modal_with_defaults(
            ActiveModal::ResetToRef {
                target: target.clone(),
                mode: ResetMode::Mixed,
            },
            ("Ref", &target),
            ("", ""),
            ("", ""),
            window,
            cx,
        );
    }

    /// `Ctrl+Shift+K`: Copies the selected commit's subject into the commit message box
    /// and opens the Commit dialog.
    pub fn shortcut_use_commit_message(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_menu = None;
        self.context_menu = None;
        let Some(c) = self.selected_commit_summary() else {
            let msg = self.t("toast.select_commit_first").to_string();
            self.notify_toast(ToastKind::Warning, msg, cx);
            return;
        };
        self.use_commit_message_for_commit(c.subject, window, cx);
    }
}
