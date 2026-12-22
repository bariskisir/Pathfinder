use crate::state::app_init_subs::{open_startup_repositories, register_app_subscriptions};
use crate::state::{
    ActiveModal, BlameHighlightMode, FilesStatusFilter, FocusedPane, PathFinderApp,
    RepoSettingsDraft, RepoSettingsTab, SplitFocusArea, UpdateUiState,
};
use crate::theme_bridge::{apply_font_and_appearance_preferences, apply_theme_preference};
use gpui_kit::component::VirtualListScrollHandle;
use gpui_kit::component::input::{EditorState, InputState, TextareaState};
use gpui_kit::{AppContext, Context, Window, px};
use pathfinder_core::{AppSettings, Catalog};
use pathfinder_git::{OutputLog, SystemGitRunner};
use std::path::PathBuf;

impl PathFinderApp {
    pub fn new(
        settings: AppSettings,
        settings_path: PathBuf,
        initial_repo: Option<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let catalog = Catalog::load_default(&settings.language);
        let palette = apply_theme_preference(settings.theme, Some(window), cx);
        let scale = settings.ui_scale_factor();
        window.set_rem_size(px(16.0 * scale));
        apply_font_and_appearance_preferences(
            settings.ui_font_family,
            settings.ui_font_size * scale,
            settings.mono_font_size * scale,
            settings.scrollbar_always_visible,
            cx,
        );
        let output_log = OutputLog::new();
        let (runner, git_installation) =
            SystemGitRunner::discover(settings.git_executable.clone(), output_log);
        let git_available = git_installation.is_available();
        let git_version = git_installation.version_display();

        let mk_ph = |k: &str, w: &mut Window, cx: &mut Context<InputState>| {
            InputState::new(w, cx).placeholder(catalog.t(k).to_string())
        };
        let file_filter_input = cx.new(|cx| mk_ph("files.filter_placeholder", window, cx));
        let branch_filter_input = cx.new(|cx| mk_ph("branches.filter_placeholder", window, cx));
        let log_search_input = cx.new(|cx| mk_ph("log.search_placeholder", window, cx));
        let blame_file_filter_input = cx.new(|cx| mk_ph("blame.filter_placeholder", window, cx));
        let commit_message_input = cx.new(|cx| {
            TextareaState::new(window, cx).placeholder(catalog.t("commit.placeholder").to_string())
        });
        let (modal_input_1, modal_input_2, modal_input_3) = (
            cx.new(|cx| InputState::new(window, cx)),
            cx.new(|cx| InputState::new(window, cx)),
            cx.new(|cx| InputState::new(window, cx)),
        );
        let (pref_git_name_input, pref_git_email_input, pref_git_path_input) = (
            cx.new(|cx| InputState::new(window, cx)),
            cx.new(|cx| InputState::new(window, cx)),
            cx.new(|cx| InputState::new(window, cx)),
        );
        let prefs_search_input = cx.new(|cx| mk_ph("prefs.search_placeholder", window, cx));
        let prefs_low_level_filter_input = cx.new(|cx| mk_ph("prefs.low_level_filter", window, cx));
        let prefs_low_level_value_input =
            cx.new(|cx| mk_ph("prefs.low_level_value_placeholder", window, cx));
        let prefs_shortcuts_filter_input = cx.new(|cx| mk_ph("prefs.low_level_filter", window, cx));
        let prefs_shortcuts_assign_input =
            cx.new(|cx| mk_ph("prefs.shortcut_col_shortcut", window, cx));
        let changes_find_input = cx.new(|cx| mk_ph("changes.find_placeholder", window, cx));
        let changes_goto_line_input =
            cx.new(|cx| mk_ph("changes.goto_line_placeholder", window, cx));
        let (
            gf_master_input,
            gf_develop_input,
            gf_feature_input,
            gf_release_input,
            gf_hotfix_input,
            gf_support_input,
            gf_version_tag_input,
        ) = (
            cx.new(|cx| InputState::new(window, cx)),
            cx.new(|cx| InputState::new(window, cx)),
            cx.new(|cx| InputState::new(window, cx)),
            cx.new(|cx| InputState::new(window, cx)),
            cx.new(|cx| InputState::new(window, cx)),
            cx.new(|cx| InputState::new(window, cx)),
            cx.new(|cx| InputState::new(window, cx)),
        );
        let code_editor_input = cx.new(|cx| {
            let mut st = EditorState::new(window, cx)
                .line_number(false)
                .folding(false)
                .soft_wrap(true);
            st.set_highlighter_factory(
                crate::ui::views::editor_highlighter::pathfinder_syntax_highlighter_factory(),
                cx,
            );
            st
        });
        let file_compare_line_input = cx.new(|cx| InputState::new(window, cx));
        let index_editor_line_input = cx.new(|cx| InputState::new(window, cx));
        let ui_scale_slider = crate::state::app_init_subs::new_ui_scale_slider(&settings, cx);

        let mut subscriptions = register_app_subscriptions(
            &file_filter_input,
            &branch_filter_input,
            &blame_file_filter_input,
            &commit_message_input,
            &log_search_input,
            &modal_input_1,
            &modal_input_2,
            &modal_input_3,
            &code_editor_input,
            &file_compare_line_input,
            &index_editor_line_input,
            &ui_scale_slider,
            window,
            cx,
        );
        for pref_input in [
            &prefs_search_input,
            &prefs_low_level_filter_input,
            &prefs_shortcuts_filter_input,
            &changes_find_input,
            &changes_goto_line_input,
        ] {
            subscriptions.push(cx.subscribe(
                pref_input,
                |_this, _inp, evt: &gpui_kit::component::input::InputEvent, cx| {
                    if matches!(evt, gpui_kit::component::input::InputEvent::Change) {
                        cx.notify();
                    }
                },
            ));
        }

        let default_perspective = settings.default_perspective;
        let auto_check_updates = settings.updates.auto_check_on_startup;
        let ci_meta_expanded = settings.ci_meta_expanded;
        let ci_show_file_paths = settings.ci_show_file_paths;
        let ci_hide_file_list = settings.ci_hide_file_list;
        let active_repo_dirs_expanded = settings.active_repo_dirs_expanded;
        let startup_modal = if git_available {
            ActiveModal::None
        } else {
            ActiveModal::GitMissing
        };

        let mut app = Self {
            ci_meta_expanded,
            ci_show_file_paths,
            ci_hide_file_list,
            active_col_resize: None,
            layout_reset_epoch: 0,
            discard_revert_to_head: true,
            discard_checked_paths: std::collections::HashSet::new(),
            push_confirm_dont_show: false,
            exit_confirm_dont_show: false,
            confirmed_exit: false,
            set_upstream_picker_open: false,
            focus_handle: cx.focus_handle(),
            modal_focus_handle: cx.focus_handle(),
            last_modal_open: false,
            file_selection_anchor: None,
            file_selection_cursor: None,
            settings,
            settings_path,
            catalog,
            palette,
            runner,
            git_installation,
            git_version,
            tabs: Vec::new(),
            active_tab_idx: 0,
            selected_repo_path: None,
            repo_remote_urls: std::collections::HashMap::new(),
            active_repo_dirs_expanded,
            perspective: default_perspective,
            focused_pane: FocusedPane::Files,
            commit_inspector_focus: SplitFocusArea::List,
            special_view_focus: SplitFocusArea::List,
            open_menu: None,
            open_toolbar_dropdown: None,
            files_status_filter: FilesStatusFilter::All,
            files_view_menu_open: false,
            journal_view_menu_open: false,
            changes_menu_open: false,
            changes_find_open: false,
            changes_find_match_idx: 0,
            changes_goto_line_open: false,
            changes_lang_picker_open: false,
            changes_syntax_override: None,
            gf_cfg_mode: pathfinder_git::GitFlowMode::Light,
            gf_cfg_remote: "origin".to_string(),
            gf_action_base: "develop".to_string(),
            gf_remote_picker_open: false,
            gf_base_picker_open: false,
            open_submenu: None,
            menu_scroll_offset: 0,
            diff_hunk_cursor: 0,
            context_menu: None,
            context_menu_scroll_offset: 0,
            context_menu_submenu: None,
            modal: startup_modal,
            pending_ssh_retry: None,
            pending_ssh_return_modal: None,
            repo_settings_tab: RepoSettingsTab::User,
            repo_settings_draft: RepoSettingsDraft::default(),
            repo_settings_initial: RepoSettingsDraft::default(),
            global_config_entries: Vec::new(),
            global_config_tab: RepoSettingsTab::User,
            global_config_draft: RepoSettingsDraft::default(),
            global_config_initial: RepoSettingsDraft::default(),
            update_state: UpdateUiState::Idle,
            toast: None,
            last_window_title: String::new(),
            active_jobs: 0,
            busy_label: None,
            open_repo_gen: 0,
            refresh_gen: 0,
            diff_gen: 0,
            commit_gen: 0,
            commit_file_gen: 0,
            stash_gen: 0,
            log_page_gen: 0,
            journal_load_gen: 0,
            refresh_in_flight: false,
            last_watcher_refresh: None,
            last_bounds_save: None,
            file_filter_input,
            branch_filter_input,
            log_search_input,
            blame_file_filter_input,
            blame_files_scroll_handle: VirtualListScrollHandle::new(),
            blame_lines_scroll_handle: VirtualListScrollHandle::new(),
            blame_commit_picker_open: false,
            blame_highlight_mode: BlameHighlightMode::ChangesSince,
            blame_highlight_commit: None,
            file_compare_scroll_handle: VirtualListScrollHandle::new(),
            pending_file_compare_scroll: std::rc::Rc::new(std::cell::Cell::new(None)),
            index_editor_scroll_handle: VirtualListScrollHandle::new(),
            pending_index_editor_scroll: None,
            index_editor_scroll_x: 0.0,
            index_editor_line_input,
            index_editor_editing_line: None,
            syncing_ie_editor: false,
            conflict_solver_scroll_handle: VirtualListScrollHandle::new(),
            hovered_gutter_block: None,
            prefs_scroll_handle: gpui_kit::ScrollHandle::new(),
            prefs_tree_scroll_handle: gpui_kit::ScrollHandle::new(),
            error_dialog_scroll_handle: gpui_kit::ScrollHandle::new(),
            commit_inspector_files_scroll: gpui_kit::ScrollHandle::new(),
            log_commit_files_scroll: gpui_kit::ScrollHandle::new(),
            wf_commit_files_scroll: gpui_kit::ScrollHandle::new(),
            fh_list_scroll: gpui_kit::ScrollHandle::new(),
            cmp_files_scroll: gpui_kit::ScrollHandle::new(),
            reflog_scroll: gpui_kit::ScrollHandle::new(),
            repos_scroll: gpui_kit::ScrollHandle::new(),
            last_viewport_width: 1200.0,
            conflict_current_idx: 0,
            conflict_manual_edit: false,
            conflict_editor_synced: false,
            conflict_overview_ruler: std::rc::Rc::new(
                crate::ui::views::overview_ruler::OverviewRulerModel::default(),
            ),
            commit_message_input,
            modal_input_1,
            modal_input_2,
            modal_input_3,
            pref_git_name_input,
            pref_git_email_input,
            pref_git_path_input,
            prefs_search_input,
            prefs_low_level_filter_input,
            prefs_low_level_value_input,
            prefs_low_level_selected_key: None,
            prefs_shortcuts_filter_input,
            prefs_shortcuts_assign_input,
            changes_find_input,
            changes_goto_line_input,
            gf_master_input,
            gf_develop_input,
            gf_feature_input,
            gf_release_input,
            gf_hotfix_input,
            gf_support_input,
            gf_version_tag_input,
            prefs_collapsed_groups: std::collections::HashSet::new(),
            prefs_editor_tab: 0,
            prefs_selected_shortcut_idx: None,
            code_editor_input,
            file_compare_line_input,
            file_compare_editing_line: None,
            syncing_fc_editor: false,
            ui_scale_slider,
            commit_inspector_change_idx: 0,
            return_commit_inspector: None,
            detail_windows: crate::ui::DetailWindowsState::new(window, cx),
            watcher_task: None,
            auto_fetch_task: None,
            _subscriptions: subscriptions,
        };
        if git_available {
            open_startup_repositories(&mut app, initial_repo, cx);
        }
        app.refresh_closed_repo_remote_urls_async(cx);
        if auto_check_updates && !cfg!(any(test, feature = "test-support")) {
            app.check_for_updates_async(false, cx);
        }
        if app.settings.telemetry_enabled && !cfg!(any(test, feature = "test-support")) {
            app.track_startup_telemetry(cx);
        }
        if !cfg!(any(test, feature = "test-support")) {
            app.start_watcher_poll_loop(cx);
            app.start_inactive_auto_fetch_loop(cx);
        }
        crate::state::window_bounds::register_main_window(
            window.window_handle(),
            cx.entity().downgrade(),
            cx,
        );
        window.focus(&app.focus_handle, cx);
        app
    }
}
