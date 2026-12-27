use crate::foundation::{Catalog, DefaultPullMode};
use crate::git::{DiffOptions, LogQuery, PullMode, SystemGitRunner};
use crate::state::{ActiveModal, LOG_PAGE_INITIAL, LogRefScope, PathFinderApp, RepoTabState, ToastKind};
use gpui_kit::{App, Context, Window};
use std::path::PathBuf;

impl PathFinderApp {
    pub fn t<'a>(&'a self, key: &'a str) -> &'a str {
        self.catalog.t(key)
    }

    pub fn tf(&self, key: &str, args: &[(&str, &str)]) -> String {
        self.catalog.t_fmt(key, args)
    }

    pub fn set_language(&mut self, locale_code: &str, cx: &mut Context<Self>) {
        self.set_language_in_window(locale_code, None, cx);
    }

    pub fn set_language_in_window(
        &mut self,
        locale_code: &str,
        window: Option<&mut Window>,
        cx: &mut Context<Self>,
    ) {
        self.catalog = Catalog::load_default(locale_code);
        self.settings.language = self.catalog.active_code().to_string();
        if let Some(w) = window {
            for (input, key) in [
                (&self.prefs_search_input, "prefs.search_placeholder"),
                (&self.prefs_low_level_filter_input, "prefs.low_level_filter"),
                (&self.prefs_low_level_value_input, "prefs.low_level_value_placeholder"),
                (&self.prefs_shortcuts_filter_input, "prefs.low_level_filter"),
                (&self.prefs_shortcuts_assign_input, "prefs.shortcut_col_shortcut"),
                (&self.changes_find_input, "changes.find_placeholder"),
                (&self.changes_goto_line_input, "changes.goto_line_placeholder"),
            ] {
                let placeholder = self.t(key).to_string();
                input.update(cx, |s, cx| s.set_placeholder(placeholder, w, cx));
            }
            let revision_ph = self.t("integration.filter").to_owned();
            self.revision_filter.update(cx, |s, cx| s.set_placeholder(revision_ph, w, cx));
            let filter_ph = self.catalog.t("files.filter_placeholder").to_string();
            let branch_ph = self.catalog.t("branches.filter_placeholder").to_string();
            let log_ph = self.catalog.t("log.search_placeholder").to_string();
            let blame_ph = self.catalog.t("blame.filter_placeholder").to_string();
            let commit_ph = self.catalog.t("commit.placeholder").to_string();
            self.file_filter_input.update(cx, |s, cx| s.set_placeholder(filter_ph, w, cx));
            self.branch_filter_input.update(cx, |s, cx| s.set_placeholder(branch_ph, w, cx));
            self.log_search_input.update(cx, |s, cx| s.set_placeholder(log_ph, w, cx));
            self.blame_file_filter_input.update(cx, |s, cx| s.set_placeholder(blame_ph, w, cx));
            self.commit_message_input.update(cx, |s, cx| s.set_placeholder(commit_ph, w, cx));
        }
        self.persist_settings();
        cx.notify();
    }

    pub fn default_pull_mode(&self) -> PullMode {
        match self.settings.default_pull_mode {
            DefaultPullMode::Merge => PullMode::Merge,
            DefaultPullMode::Rebase => PullMode::Rebase,
            DefaultPullMode::FastForwardOnly => PullMode::FastForwardOnly,
        }
    }

    pub fn recheck_system_git(&mut self, custom_path: Option<PathBuf>, cx: &mut Context<Self>) -> bool {
        let cleaned = custom_path.filter(|p| !p.as_os_str().is_empty());
        self.settings.git_executable = cleaned.clone();
        let output_log = self.runner.output_log().clone();
        let (runner, status) = SystemGitRunner::discover(cleaned, output_log);
        self.runner = runner;
        self.git_version = status.version_display();
        let ok = status.is_available();
        self.git_installation = status;
        self.persist_settings();
        if ok {
            for tab in &mut self.tabs {
                tab.repo = tab.repo.with_runner(self.runner.clone());
            }
            if self.modal == ActiveModal::GitMissing {
                self.modal = ActiveModal::None;
            }
            let msg = self.tf("toast.git_detected", &[("version", &self.git_version)]);
            self.notify_toast(ToastKind::Success, msg, cx);
        } else {
            self.notify_toast(ToastKind::Error, self.t("git_missing.title").to_string(), cx);
        }
        cx.notify();
        ok
    }

    pub fn diff_options(&self) -> DiffOptions {
        DiffOptions {
            context_lines: if self.settings.diff_compact { self.settings.diff_context_lines } else { 10_000 },
            ignore_whitespace: self.settings.ignore_whitespace,
            ignore_case: self.settings.diff_ignore_case,
            ignore_eol: self.settings.diff_ignore_eol,
            word_level: self.settings.word_level_diff,
            max_lines: self.settings.max_diff_lines,
        }
    }

    pub fn current_log_query(&self, cx: &App) -> LogQuery {
        let raw = self.log_search_input.read(cx).value().to_string();
        let trimmed = raw.trim();
        let (all_refs, branch_or_ref, first_parent, date_order) = match self.active_tab() {
            Some(tab) => match &tab.log_ref_scope {
                LogRefScope::AllRefs => (true, None, tab.log_first_parent, tab.log_date_order),
                LogRefScope::CurrentBranch => {
                    (false, Some("HEAD".to_string()), tab.log_first_parent, tab.log_date_order)
                }
                LogRefScope::SelectedRef(r) => (false, Some(r.clone()), tab.log_first_parent, tab.log_date_order),
            },
            None => (true, None, false, false),
        };
        let checked_refs = self.active_tab().map(|t| t.log_checked_refs.clone()).unwrap_or_default();
        let mut q = LogQuery {
            all_refs: all_refs && checked_refs.is_empty(),
            branch_or_ref: if checked_refs.is_empty() { branch_or_ref } else { None },
            extra_refs: checked_refs,
            first_parent,
            date_order,
            max_count: LOG_PAGE_INITIAL,
            skip: 0,
            ..Default::default()
        };
        if let Some(pickaxe) = trimmed.strip_prefix("-S:") {
            q.pickaxe_content = Some(pickaxe.trim().to_string());
        } else if let Some(author) = trimmed.strip_prefix("author:") {
            q.search_author = Some(author.trim().to_string());
        } else if let Some(path) = trimmed.strip_prefix("file:") {
            q.path_filter = Some(path.trim().to_string());
            q.follow_renames = true;
        } else if let Some(since) = trimmed.strip_prefix("since:") {
            q.since = Some(since.trim().to_string());
        } else if !trimmed.is_empty() {
            q.search_message = Some(trimmed.to_string());
        }
        q
    }

    pub fn active_tab(&self) -> Option<&RepoTabState> {
        self.tabs.get(self.active_tab_idx)
    }

    pub fn active_tab_mut(&mut self) -> Option<&mut RepoTabState> {
        self.tabs.get_mut(self.active_tab_idx)
    }

    pub(crate) fn cancel_preferences(&mut self, cx: &mut Context<Self>) {
        self.modal = ActiveModal::None;
        if let Some(settings) = self.original_preferences.take() {
            let changed = self.settings.git_executable != settings.git_executable;
            let refresh = self.settings.detect_renames != settings.detect_renames
                || self.settings.detect_renames_untracked != settings.detect_renames_untracked;
            self.settings = settings;
            if changed {
                self.recheck_system_git(self.settings.git_executable.clone(), cx);
            }
            if refresh {
                self.refresh_active_repo_with_recount(false, cx);
            }
            let lang = self.settings.language.clone();
            self.catalog = Catalog::load_default(&lang);
            self.persist_settings();
            if let Some(wh) = self.detail_windows.main_window {
                self.defer_in_window(
                    wh,
                    |a, w, cx| {
                        let lang = a.settings.language.clone();
                        a.code_editor_input
                            .update(cx, |s, cx| s.set_show_whitespaces(a.settings.show_whitespace_chars, w, cx));
                        w.set_rem_size(gpui_kit::px(16.0 * a.settings.ui_scale_factor()));
                        a.ui_scale_slider
                            .update(cx, |s, cx| s.set_value(f32::from(a.settings.ui_scale_percent), w, cx));
                        a.set_language_in_window(&lang, Some(w), cx);
                        a.refresh_theme(None, Some(w), cx);
                    },
                    cx,
                );
            }
        }
        cx.notify();
    }

    pub fn persist_settings(&self) {
        self.settings_failure.set(self.settings.save_to_path(&self.settings_path).is_err());
    }
}
