use super::*;
use crate::state::{Integration, IntegrationAction, RevisionPicker};

fn repo_with_side_branch() -> (TempDir, GitRepository, String) {
    let (dir, repo) = create_temp_git_repo();
    repo.create_branch("topic", None, true).unwrap();
    fs::write(dir.path().join("feature.txt"), "topic").unwrap();
    repo.stage_files(&["feature.txt".to_owned()]).unwrap();
    repo.commit(&CommitOptions { message: "side change".into(), ..Default::default() }).unwrap();
    let hash = repo.status(false).unwrap().branch.oid.unwrap();
    repo.checkout("main").unwrap();
    (dir, repo, hash)
}

fn click(cx: &mut VisualTestContext, id: &'static str) {
    cx.update(|w, cx| w.draw(cx).clear(cx));
    let pos = cx.debug_bounds(id).unwrap_or_else(|| panic!("Missing {id}")).center();
    cx.simulate_mouse_move(pos, None, Default::default());
    cx.simulate_click(pos, Default::default());
    cx.run_until_parked();
    cx.update(|w, cx| w.draw(cx).clear(cx));
}

fn picker(app: &PathFinderApp) -> &RevisionPicker {
    let ActiveModal::Integration(picker) = &app.modal else { panic!("Expected a revision picker") };
    picker
}

#[test]
fn toolbar_presets_and_partial_preferences_hide_integration_by_default() {
    for buttons in [
        ToolbarButtonsVisibility::default(),
        ToolbarButtonsVisibility::compact_preset(),
        serde_json::from_str(r#"{"push":false}"#).unwrap(),
    ] {
        assert!(!buttons.merge && !buttons.rebase);
    }
    let explicit: ToolbarButtonsVisibility = serde_json::from_str(r#"{"merge":true,"rebase":true}"#).unwrap();
    assert!(explicit.merge && explicit.rebase);
}

#[gpui_kit::test]
fn integration_toolbar_dialogs_select_filter_and_cancel(cx: &mut TestAppContext) {
    let (dir, repo, side) = repo_with_side_branch();
    let initial = repo.status(false).unwrap().branch.oid.unwrap();
    let (app, cx, _prefs) = init_parity_app(cx, &dir);
    cx.update(|w, cx| w.draw(cx).clear(cx));
    assert!(cx.debug_bounds("tb-merge").is_none());
    assert!(cx.debug_bounds("tb-rebase").is_none());
    app.update(cx, |app, cx| {
        app.settings.toolbar_buttons.merge = true;
        app.settings.toolbar_buttons.rebase = true;
        cx.notify();
    });
    click(cx, "tb-merge");
    let mut x = -1.;
    for id in ["m-merge-ok", "m-merge-worktree", "m-merge-squash", "m-cancel"] {
        let pos = f32::from(cx.debug_bounds(id).unwrap_or_else(|| panic!("Missing {id}")).origin.x);
        assert!(pos > x, "Wrong button order at {id}");
        x = pos;
    }
    app.read_with(cx, |app, _| {
        assert_eq!(picker(app).operation, Integration::Merge);
        assert_eq!(picker(app).selected(), Some(initial.as_str()));
    });
    click(cx, "revision-branches");
    click(cx, "revision-regex");
    for (query, count) in [("[", 0), ("^TOP(IC)$", 1), ("", 2)] {
        app.update_in(cx, |app, w, cx| app.revision_filter.update(cx, |s, cx| s.replace_all(query, w, cx)));
        cx.run_until_parked();
        app.read_with(cx, |app, _| {
            let state = picker(app);
            assert!(state.branches_only && state.regex);
            assert_eq!(state.visible.len(), count);
            assert_eq!(state.invalid_pattern, count == 0);
            if count == 1 {
                assert_eq!(state.selected(), Some(side.as_str()));
            }
        });
    }
    click(cx, "m-cancel");
    click(cx, "tb-rebase");
    assert!(cx.debug_bounds("m-merge-ok").is_none());
    click(cx, "m-rebase-ok");
    app.read_with(cx, |app, _| {
        assert_eq!(picker(app).operation, Integration::Rebase);
        assert!(!picker(app).can_submit());
    });
    click(cx, "revision-0");
    app.read_with(cx, |app, _| {
        assert_eq!(picker(app).selected(), Some(side.as_str()));
        assert!(picker(app).can_submit());
    });
    click(cx, "m-cancel");
    assert_eq!(repo.status(false).unwrap().branch.oid.as_deref(), Some(initial.as_str()));
    app.update_in(cx, |app, w, cx| app.open_integration(Integration::Merge, "topic", w, cx));
    cx.run_until_parked();
    app.read_with(cx, |app, _| assert_eq!(picker(app).selected(), Some(side.as_str())));
    click(cx, "m-merge-worktree");
    assert_eq!(repo.status(false).unwrap().branch.oid.as_deref(), Some(initial.as_str()));
    assert!(repo.git_dir().join("MERGE_HEAD").is_file());
    assert!(dir.path().join("feature.txt").is_file());
}

#[test]
fn integration_actions_respect_fast_forward_and_squash_semantics() {
    for action in [IntegrationAction::MergeCommit, IntegrationAction::Squash, IntegrationAction::Rebase] {
        let (dir, repo, side) = repo_with_side_branch();
        let before = repo.status(false).unwrap().branch.oid.unwrap();
        action.run(&repo, &side).unwrap();
        let commit = &repo.log(&LogQuery::default()).unwrap()[0];
        match action {
            IntegrationAction::MergeCommit => assert_eq!(commit.parents, vec![before, side]),
            IntegrationAction::Squash => {
                assert_eq!(commit.hash, before);
                assert!(!repo.git_dir().join("MERGE_HEAD").exists());
            }
            IntegrationAction::Rebase => assert_eq!(commit.hash, side),
            IntegrationAction::WorkingTree => unreachable!(),
        }
        assert!(dir.path().join("feature.txt").is_file());
    }
}

#[gpui_kit::test]
fn revision_commands_choose_target_before_confirmation(cx: &mut TestAppContext) {
    use crate::actions::{
        CherryPickSelectedCommit, CloseModalOrMenu, OpenCheckoutDialog, ResetAdvancedSelectedCommit,
        ResetSelectedCommit, RevertSelectedCommit,
    };
    let (dir, repo, side) = repo_with_side_branch();
    let initial = repo.status(false).unwrap();
    let (app, cx, _prefs) = init_parity_app(cx, &dir);
    app.update_in(cx, |a, w, cx| {
        a.settings.confirm_pick_or_revert = true;
        a.focus_pane(crate::state::FocusedPane::Files, w, cx);
    });
    for (op, id) in [
        (Integration::Checkout, "select-checkout"),
        (Integration::ResetAdvanced, "select-reset-advanced"),
        (Integration::Reset, "select-reset"),
        (Integration::CherryPick, "select-pick"),
        (Integration::Revert, "select-revert"),
    ] {
        cx.update(|w, cx| match op {
            Integration::Checkout => w.dispatch_action(Box::new(OpenCheckoutDialog), cx),
            Integration::ResetAdvanced => w.dispatch_action(Box::new(ResetAdvancedSelectedCommit), cx),
            Integration::Reset => w.dispatch_action(Box::new(ResetSelectedCommit), cx),
            Integration::CherryPick => w.dispatch_action(Box::new(CherryPickSelectedCommit), cx),
            _ => w.dispatch_action(Box::new(RevertSelectedCommit), cx),
        });
        cx.run_until_parked();
        app.read_with(cx, |a, _| assert_eq!(picker(a).operation, op));
        if op == Integration::CherryPick {
            cx.update(|w, cx| w.draw(cx).clear(cx));
            let first = cx.debug_bounds("revision-0").unwrap().center();
            let second = cx.debug_bounds("revision-1").unwrap().center();
            cx.simulate_click(first, Default::default());
            cx.simulate_click(second, gpui_kit::Modifiers { shift: true, ..Default::default() });
            cx.run_until_parked();
            app.read_with(cx, |a, _| assert!(picker(a).is_selected(0) && picker(a).is_selected(1)));
        }
        for query in ["missing-target", "topic"] {
            app.update_in(cx, |a, w, cx| a.revision_filter.update(cx, |s, cx| s.replace_all(query, w, cx)));
            cx.run_until_parked();
            click(cx, id);
            app.read_with(cx, |a, cx| {
                if query == "missing-target" {
                    assert!(!picker(a).can_submit());
                } else {
                    match (&a.modal, op) {
                        (ActiveModal::CheckoutRef, Integration::Checkout) => {
                            assert_eq!(a.modal_input_1.read(cx).value().as_ref(), side.as_str())
                        }
                        (ActiveModal::ResetToRef { target, .. }, Integration::ResetAdvanced) => {
                            assert_eq!(target, &side)
                        }
                        (ActiveModal::ResetConfirm { hash, .. }, Integration::Reset)
                        | (ActiveModal::CherryPickOptions { hash, .. }, Integration::CherryPick)
                        | (ActiveModal::RevertOptions { hash, .. }, Integration::Revert) => {
                            assert_eq!(hash, &side)
                        }
                        _ => panic!("Missing confirmation"),
                    }
                }
            });
        }
        if op == Integration::ResetAdvanced {
            for id in ["rm-Keep", "rm-Merge"] {
                click(cx, id);
            }
            app.read_with(cx,|a,_|assert!(matches!(&a.modal,ActiveModal::ResetToRef{target,mode:crate::git::ResetMode::Merge} if target==&side)));
        }
        cx.update(|w, cx| w.dispatch_action(Box::new(CloseModalOrMenu), cx));
        cx.run_until_parked();
    }
    app.update(cx, |a, _| a.settings.confirm_before_push = true);
    cx.update(|w, cx| w.dispatch_action(Box::new(crate::actions::SyncRepo), cx));
    cx.run_until_parked();
    app.read_with(cx, |a, _| assert!(matches!(a.modal, ActiveModal::ConfirmSync { .. })));
    click(cx, "m-cancel");
    app.read_with(cx, |a, _| assert_eq!(a.modal, ActiveModal::None));
    assert_eq!(repo.status(false).unwrap(), initial);
    assert!(!dir.path().join("feature.txt").exists());
}
