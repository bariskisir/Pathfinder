use super::common::*;
use crate::foundation::AppSettings;
use crate::git::DiffScope;
use crate::state::{FocusedPane, PathFinderApp};
use gpui_kit::{Modifiers, TestAppContext};
use tempfile::TempDir;

#[gpui_kit::test]
fn working_tree_startup_shows_staged_and_unstaged_diffs_on_click(cx: &mut TestAppContext) {
    let (dir, repo) = create_repo_with_files(&["a.txt", "b.txt", "c.txt"]);
    repo.stage_files(&["a.txt".into(), "b.txt".into()]).unwrap();
    let config = TempDir::new().unwrap();
    cx.update(gpui_kit::init);
    let (app, vcx) = cx.add_window_view(|window, cx| {
        let mut settings = AppSettings::default();
        settings.updates.auto_check_on_startup = false;
        settings.diff_scope_automatic = false;
        settings.open_tabs = vec![dir.path().to_path_buf()];
        settings.reopen_last_repos = true;
        PathFinderApp::new(settings, config.path().join("preferences.json"), None, window, cx)
    });
    vcx.run_until_parked();
    for (row, path, scope) in [
        (None, "a.txt", DiffScope::IndexVsHead),
        (Some("file-row-1"), "b.txt", DiffScope::IndexVsHead),
        (Some("file-row-2"), "c.txt", DiffScope::WorkingTreeVsIndex),
        (Some("file-row-0"), "a.txt", DiffScope::IndexVsHead),
    ] {
        if let Some(row) = row {
            click_selector(vcx, row, Modifiers::default());
        }
        app.read_with(vcx, |a, _| {
            let tab = a.active_tab().unwrap();
            assert_eq!(tab.selected_files, [path]);
            assert_eq!(tab.diff_scope, scope);
            assert_eq!(tab.current_diffs[0].display_path(), path);
            assert_eq!(a.focused_pane, FocusedPane::Files);
            assert!(!a.settings.diff_scope_automatic);
        });
        assert!(bounds_of(vcx, "ch-gutter-col-0").size.height > gpui_kit::px(0.0));
    }
    app.update(vcx, |a, cx| {
        a.set_explicit_diff_scope(DiffScope::WorkingTreeVsIndex, cx);
        a.refresh_active_repo(cx);
    });
    vcx.run_until_parked();
    click_selector(vcx, "file-row-1", Modifiers::default());
    app.read_with(vcx, |a, _| {
        let tab = a.active_tab().unwrap();
        assert_eq!(tab.selected_files, ["b.txt"]);
        assert_eq!(tab.diff_scope, DiffScope::WorkingTreeVsIndex);
        assert!(tab.current_diffs.is_empty());
    });
}
