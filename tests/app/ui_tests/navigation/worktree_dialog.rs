use super::{common::prelude::*, menu_parity::click_sel};

#[gpui_kit::test]
fn repository_menu_worktree_selection_and_cancellation(cx: &mut TestAppContext) {
    let (dir, repo) = create_temp_git_repo();
    repo.create_branch("topic", None, false).unwrap();
    let dest_dir = TempDir::new().unwrap();
    let dest = dest_dir.path().join("linked tree");
    let before = repo.status(false).unwrap();
    let settings_dir = TempDir::new().unwrap();
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::actions::bind_shortcuts(cx);
    });
    let (app, v) = cx.add_window_view(|w, cx| {
        let mut settings = AppSettings::default();
        settings.updates.auto_check_on_startup = false;
        PathFinderApp::new(
            settings,
            settings_dir.path().join("preferences.json"),
            Some(dir.path().to_owned()),
            w,
            cx,
        )
    });
    v.run_until_parked();

    click_sel(v, "menu-btn-Repository");
    click_sel(v, "mi-add-worktree");
    app.read_with(v, |a, _| assert_eq!(a.available_worktree_branches(), ["topic"]));
    assert!(v.debug_bounds("worktree-create").is_none());
    click_sel(v, "worktree-option-0");
    app.update_in(v, |a, w, cx| {
        a.modal_input_1.update(cx, |s, cx| s.set_value(dest.to_string_lossy().into_owned(), w, cx));
        cx.notify();
    });
    click_sel(v, "worktree-create");
    assert!(dest.join("src/main.rs").is_file());
    for confirm in [false, true] {
        click_sel(v, "menu-btn-Repository");
        click_sel(v, "mi-remove-worktree");
        assert!(v.debug_bounds("worktree-remove").is_none());
        assert!(v.debug_bounds("worktree-option-1").is_none());
        click_sel(v, "worktree-option-0");
        click_sel(v, if confirm { "worktree-remove" } else { "m-cancel" });
        assert_eq!(dest.exists(), !confirm);
        if !confirm {
            repo.lock_worktree(&dest, None).unwrap();
            click_sel(v, "menu-btn-Repository");
            click_sel(v, "mi-remove-worktree");
            assert!(v.debug_bounds("worktree-option-0").is_none());
            click_sel(v, "m-cancel");
            repo.unlock_worktree(&dest).unwrap();
        }
    }
    click_sel(v, "menu-btn-Repository");
    click_sel(v, "mi-prune-worktrees");
    assert!(v.debug_bounds("worktree-prune").is_none());
    click_sel(v, "m-cancel");
    let after = repo.status(false).unwrap();
    assert_eq!(before.branch.oid, after.branch.oid);
    assert!(after.entries.is_empty());
    assert_eq!(fs::read_to_string(dir.path().join("src/main.rs")).unwrap(), "fn main() {}\n");
}
