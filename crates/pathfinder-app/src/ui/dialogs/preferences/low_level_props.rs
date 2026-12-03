use crate::state::PathFinderApp;
use gpui_kit::Context;
use pathfinder_core::AppSettings;

pub(super) type PropToggleFn = Box<dyn Fn(&mut PathFinderApp, &mut Context<PathFinderApp>)>;

pub(super) struct PropRow {
    pub key: &'static str,
    pub val: String,
    pub toggle: Option<PropToggleFn>,
}

fn bool_row(key: &'static str, val: bool, f: impl Fn(&mut AppSettings) + 'static) -> PropRow {
    PropRow {
        key,
        val: val.to_string(),
        toggle: Some(Box::new(move |a, cx| {
            f(&mut a.settings);
            a.persist_settings();
            cx.notify();
        })),
    }
}

fn ro_row(key: &'static str, val: impl ToString) -> PropRow {
    PropRow {
        key,
        val: val.to_string(),
        toggle: None,
    }
}

pub(super) fn build_low_level_props(s: &AppSettings) -> Vec<PropRow> {
    vec![
        bool_row("ui.showToolbar", s.show_toolbar, |st| {
            st.show_toolbar = !st.show_toolbar
        }),
        bool_row("ui.doubleClickStages", s.double_click_stages, |st| {
            st.double_click_stages = !st.double_click_stages
        }),
        bool_row(
            "ui.scrollbarAlwaysVisible",
            s.scrollbar_always_visible,
            |st| st.scrollbar_always_visible = !st.scrollbar_always_visible,
        ),
        ro_row("ui.fontSize", format!("{:.1}", s.ui_font_size)),
        ro_row("ui.monoFontSize", format!("{:.1}", s.mono_font_size)),
        ro_row("ui.language", &s.language),
        bool_row("diff.compact", s.diff_compact, |st| {
            st.diff_compact = !st.diff_compact
        }),
        bool_row("diff.wordWrap", s.diff_word_wrap, |st| {
            st.diff_word_wrap = !st.diff_word_wrap
        }),
        bool_row("diff.ignoreWhitespace", s.ignore_whitespace, |st| {
            st.ignore_whitespace = !st.ignore_whitespace
        }),
        bool_row("diff.wordLevel", s.word_level_diff, |st| {
            st.word_level_diff = !st.word_level_diff
        }),
        bool_row("diff.showLineNumbers", s.show_line_numbers, |st| {
            st.show_line_numbers = !st.show_line_numbers
        }),
        ro_row("diff.contextLines", s.diff_context_lines),
        ro_row("diff.maxLines", s.max_diff_lines),
        bool_row("git.allowForcePush", s.allow_force_push, |st| {
            st.allow_force_push = !st.allow_force_push
        }),
        bool_row("git.pullAutostash", s.pull_autostash, |st| {
            st.pull_autostash = !st.pull_autostash
        }),
        bool_row("git.fetchPrune", s.fetch_prune, |st| {
            st.fetch_prune = !st.fetch_prune
        }),
        bool_row("git.fetchTags", s.fetch_tags, |st| {
            st.fetch_tags = !st.fetch_tags
        }),
        bool_row("git.autoRefresh", s.auto_refresh_enabled, |st| {
            st.auto_refresh_enabled = !st.auto_refresh_enabled
        }),
        ro_row("git.commitSubjectLimit", s.commit_subject_limit),
        bool_row(
            "files.separateWorkingTreeAndIndex",
            s.file_filters.separate_working_tree_and_index,
            |st| {
                st.file_filters.separate_working_tree_and_index =
                    !st.file_filters.separate_working_tree_and_index
            },
        ),
        bool_row(
            "files.recursiveSubdirectories",
            s.file_filters.recursive_subdirectories,
            |st| {
                st.file_filters.recursive_subdirectories = !st.file_filters.recursive_subdirectories
            },
        ),
        bool_row(
            "files.showAssumeUnchanged",
            s.file_filters.show_assume_unchanged,
            |st| st.file_filters.show_assume_unchanged = !st.file_filters.show_assume_unchanged,
        ),
        bool_row("files.showSkipped", s.file_filters.show_skipped, |st| {
            st.file_filters.show_skipped = !st.file_filters.show_skipped
        }),
        bool_row(
            "files.showRenameSources",
            s.file_filters.show_rename_sources,
            |st| st.file_filters.show_rename_sources = !st.file_filters.show_rename_sources,
        ),
        bool_row(
            "updates.autoCheckOnStartup",
            s.updates.auto_check_on_startup,
            |st| st.updates.auto_check_on_startup = !st.updates.auto_check_on_startup,
        ),
    ]
}
