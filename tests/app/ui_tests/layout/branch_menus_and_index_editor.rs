use super::common::prelude::*;
use crate::foundation::DiffViewMode;
use crate::git::DiffScope;
use crate::state::BranchSectionKind;
use std::process::Command;

fn init_test_app<'a>(
    cx: &'a mut TestAppContext,
    repo_dir: &TempDir,
) -> (gpui_kit::Entity<PathFinderApp>, &'a mut gpui_kit::VisualTestContext, TempDir) {
    let settings_dir = TempDir::new().unwrap();
    let settings_path = settings_dir.path().join("preferences.json");

    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::actions::bind_shortcuts(cx);
    });

    let (app_entity, vcx) = cx.add_window_view(|window, cx| {
        let mut settings = AppSettings::default();
        settings.updates.auto_check_on_startup = false;
        PathFinderApp::new(settings, settings_path.clone(), Some(repo_dir.path().to_path_buf()), window, cx)
    });
    vcx.run_until_parked();
    (app_entity, vcx, settings_dir)
}

fn assert_vertical_order(vcx: &mut VisualTestContext, ids: &[&'static str], label: &str) {
    let mut prev_y = -1.0_f32;
    for &sel in ids {
        let bounds = vcx.debug_bounds(sel).unwrap_or_else(|| panic!("expected `{sel}` in {label}"));
        let y = f32::from(bounds.origin.y);
        assert!(y > prev_y, "expected `{sel}` (y={y}) below previous item (y={prev_y}) in {label}");
        prev_y = y;
    }
}

fn click_sel(vcx: &mut VisualTestContext, sel: &'static str) {
    vcx.run_until_parked();
    vcx.update(|w, cx| w.draw(cx).clear(cx));
    let pos = vcx.debug_bounds(sel).unwrap_or_else(|| panic!("missing `{sel}`")).center();
    vcx.simulate_mouse_move(pos, None, Default::default());
    vcx.simulate_click(pos, Default::default());
    vcx.run_until_parked();
    vcx.update(|w, cx| w.draw(cx).clear(cx));
}

#[gpui_kit::test]
fn test_branch_and_remote_context_menu_layouts(cx: &mut TestAppContext) {
    let (repo_dir, repo) = create_temp_git_repo();
    Command::new("git")
        .args(["remote", "add", "origin", "https://github.com/octo/repo.git"])
        .current_dir(repo.root())
        .output()
        .unwrap();
    let (app_entity, vcx, _settings_dir) = init_test_app(cx, &repo_dir);

    vcx.update(|_w, cx| {
        app_entity.update(cx, |app, cx| {
            app.open_context_menu(
                ContextMenuTarget::LocalBranch { name: "master".into(), is_current: true },
                point(px(24.0), px(12.0)),
                cx,
            );
        });
    });
    vcx.update(|w, cx| w.draw(cx).clear(cx));

    assert_vertical_order(
        vcx,
        &[
            "ctx-br-co",
            "ctx-br-mg",
            "ctx-br-rb",
            "ctx-br-ff",
            "ctx-br-push",
            "ctx-br-push-to",
            "ctx-br-filter-log",
            "ctx-br-rst",
            "ctx-br-rst-adv",
            "ctx-br-ren",
            "ctx-br-del",
            "ctx-br-up",
            "ctx-br-unset-up",
            "ctx-br-copy-link",
            "ctx-br-copy-name",
            "ctx-br-tag-details",
        ],
        "LocalBranch context menu",
    );

    click_sel(vcx, "ctx-br-copy-link");
    app_entity.read_with(vcx, |app, _| {
        let txt = app.toast.as_ref().map(|t| t.text.as_str()).unwrap_or_default();
        assert!(txt.contains("https://github.com/octo/repo/tree/"), "{txt}");
    });

    vcx.update(|_w, cx| {
        app_entity.update(cx, |app, cx| {
            app.open_context_menu(
                ContextMenuTarget::RemoteBranch { name: "origin/main".into() },
                point(px(24.0), px(12.0)),
                cx,
            );
        });
    });
    vcx.update(|w, cx| w.draw(cx).clear(cx));
    assert_vertical_order(
        vcx,
        &[
            "ctx-rbr-co",
            "ctx-rbr-mg",
            "ctx-rbr-rb",
            "ctx-rbr-push",
            "ctx-rbr-push-to",
            "ctx-rbr-filter-log",
            "ctx-rbr-rst",
            "ctx-rbr-rst-adv",
            "ctx-rbr-del",
            "ctx-rbr-copy-link",
            "ctx-rbr-copy-name",
            "ctx-rbr-tag-details",
        ],
        "RemoteBranch context menu",
    );

    vcx.update(|_w, cx| {
        app_entity.update(cx, |app, cx| {
            app.open_context_menu(
                ContextMenuTarget::BranchSection {
                    kind: BranchSectionKind::Remote("origin".into()),
                    url: Some("https://github.com/octo/repo.git".into()),
                },
                point(px(24.0), px(12.0)),
                cx,
            );
        });
    });
    vcx.update(|w, cx| w.draw(cx).clear(cx));
    assert_vertical_order(
        vcx,
        &[
            "ctx-rem-push-to",
            "ctx-rem-pull",
            "ctx-rem-fetch",
            "ctx-rem-fetch-more",
            "ctx-rem-rename",
            "ctx-rem-remove",
            "ctx-rem-copy-url",
            "ctx-rem-set-depth",
            "ctx-rem-providers",
            "ctx-rem-props",
            "ctx-rem-tag-details",
        ],
        "Remote group context menu",
    );

    let prov_bounds = vcx.debug_bounds("ctx-rem-providers").unwrap();
    vcx.simulate_mouse_move(prov_bounds.center(), None, Default::default());
    vcx.simulate_click(prov_bounds.center(), Default::default());
    vcx.update(|w, cx| w.draw(cx).clear(cx));
    assert!(vcx.debug_bounds("ctx-sub-rem-providers").is_some());
    assert!(vcx.debug_bounds("ctx-rem-prov-open").is_some());
    assert!(vcx.debug_bounds("ctx-rem-prov-prs").is_none());

    click_sel(vcx, "ctx-rem-rename");
    app_entity.read_with(vcx, |app, _| {
        assert!(matches!(
            &app.modal,
            ActiveModal::RenameRemote { old_name } if old_name == "origin"
        ));
    });
    click_sel(vcx, "m-cancel");

    vcx.update(|_w, cx| {
        app_entity.update(cx, |app, cx| {
            app.open_context_menu(
                ContextMenuTarget::BranchSection { kind: BranchSectionKind::Local, url: None },
                point(px(24.0), px(12.0)),
                cx,
            );
        });
    });
    vcx.update(|w, cx| w.draw(cx).clear(cx));
    assert_vertical_order(vcx, &["ctx-sec-add-branch", "ctx-sec-tag-details"], "Local group");
}

#[gpui_kit::test]
fn test_context_menu_submenu_near_bottom_does_not_shift_parent_menu(cx: &mut TestAppContext) {
    let (repo_dir, repo) = create_temp_git_repo();
    Command::new("git")
        .args(["remote", "add", "origin", "https://github.com/octo/repo.git"])
        .current_dir(repo.root())
        .output()
        .unwrap();
    let (app_entity, vcx, _settings_dir) = init_test_app(cx, &repo_dir);

    let vp_h = vcx.update(|w, _| f32::from(w.viewport_size().height));
    vcx.update(|_w, cx| {
        app_entity.update(cx, |app, cx| {
            app.open_context_menu(
                ContextMenuTarget::BranchSection {
                    kind: BranchSectionKind::Remote("origin".into()),
                    url: Some("https://github.com/octo/repo.git".into()),
                },
                point(px(24.0), px(vp_h - 40.0)),
                cx,
            );
        });
    });
    vcx.update(|w, cx| w.draw(cx).clear(cx));

    let prov_bounds_before = vcx.debug_bounds("ctx-rem-providers").expect("ctx-rem-providers");
    let y_before = f32::from(prov_bounds_before.origin.y);

    vcx.simulate_mouse_move(prov_bounds_before.center(), None, Default::default());
    vcx.update(|w, cx| w.draw(cx).clear(cx));
    vcx.update(|w, cx| w.draw(cx).clear(cx));

    let sub_bounds = vcx
        .debug_bounds("ctx-sub-rem-providers")
        .expect("hovering `Providers` near bottom edge must open `ctx-sub-rem-providers`");
    assert!(
        f32::from(sub_bounds.bottom()) <= vp_h,
        "submenu must stay inside viewport bottom ({} <= {vp_h})",
        f32::from(sub_bounds.bottom())
    );
    let prov_bounds_after = vcx.debug_bounds("ctx-rem-providers").expect("ctx-rem-providers after hover");
    let y_after = f32::from(prov_bounds_after.origin.y);
    assert!(
        (y_after - y_before).abs() < 0.5,
        "opening submenu must never shift parent context menu vertically (before={y_before}, after={y_after})"
    );
}

#[path = "index_transfers.rs"]
mod index_transfers;
