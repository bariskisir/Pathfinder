use crate::foundation::Catalog;
use crate::state::PrefsTab;

pub(super) fn matched_option(tab: PrefsTab, query: &str, cat: &Catalog) -> Option<(String, Option<u8>)> {
    if query.is_empty() {
        return None;
    }

    let (labels, editor_tab): (&[&str], _) = match tab {
        PrefsTab::Workspace => (
            &[
                "default_perspective",
                "reopen_last_repos",
                "confirm_before_exit",
                "show_repository_path",
                "journal_position_heading",
                "panes_heading",
                "filters_heading",
                "confirm_discard",
            ],
            None,
        ),
        PrefsTab::Git => (
            &[
                "commit_subject_limit",
                "commit_line_guides",
                "commit_strip_ws",
                "commit_comment_mode",
                "detect_renames",
                "detect_renames_untracked",
                "warn_submodule_config",
                "allow_modify_pushed",
                "confirm_pick_or_revert",
                "autofetch_inactive",
                "default_pull_mode",
                "pull_autostash",
                "fetch_prune",
                "fetch_tags",
                "confirm_before_push",
                "allow_force_push",
                "auto_refresh",
            ],
            None,
        ),
        PrefsTab::StandardWindow => (&["reopen_last_repos", "auto_refresh"], None),
        PrefsTab::LogWorkingTree => (&["detect_renames"], None),
        PrefsTab::LogOptions => (&["verbose_dates"], None),
        PrefsTab::BackgroundCommands => (&["refresh_in_background", "auto_refresh"], None),
        PrefsTab::GitExecutable => (&["git_path_override", "git_user_name", "git_user_email"], None),
        PrefsTab::GitConfig => (&["config_user_file", "config_system_file"], None),
        PrefsTab::Authentication => (&[], None),
        PrefsTab::Appearance => (
            &[
                "theme_heading",
                "ui_scale_heading",
                "language_heading",
                "show_welcome_dialog",
                "dblclick_file_heading",
                "filename_match_heading",
                "date_format",
                "verbose_dates",
                "scrollbar_always",
            ],
            None,
        ),
        PrefsTab::Diff => (
            &[
                "context_lines",
                "max_diff_lines",
                "diff_compact",
                "diff_word_wrap",
                "ignore_whitespace",
                "word_level_diff",
                "show_line_numbers",
                "editor_show_ws",
                "editor_highlight_line",
            ],
            Some(1),
        ),
        PrefsTab::Shortcuts => (&["shortcut_assign", "shortcut_clear", "shortcut_reset"], None),
        PrefsTab::ExternalTools => (&["add_external_tool"], None),
        PrefsTab::DiffTools => (&["compare_wt_when_staged"], None),
        PrefsTab::ConflictSolvers => (&["show_resolve_dialog_ext"], None),
        PrefsTab::Telemetry => (&["telemetry_share"], None),
        PrefsTab::Updates => {
            (&["release_feed", "auto_check_updates", "include_prereleases", "check_updates_now"], None)
        }
        PrefsTab::LowLevel => (&["low_level_filter", "low_level_reset"], None),
    };

    labels
        .iter()
        .map(|label| cat.t(&format!("prefs.{label}")).to_string())
        .find(|label| label_matches(label, query))
        .map(|label| (label, editor_tab))
}

pub(super) fn label_matches(label: &str, query: &str) -> bool {
    let label = label.to_lowercase();
    let label = label.replace("i\u{307}", "i");
    query.split_whitespace().all(|term| label.contains(term))
}
