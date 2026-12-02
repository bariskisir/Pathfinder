use super::common::prelude::*;

pub fn verify_remote_and_compare(
    app_entity: &Entity<PathFinderApp>,
    repo: &GitRepository,
    first_sha: &str,
    side_sha: &str,
    cx: &mut VisualTestContext,
) {
    // 3. Stash preview / drop / clear
    app_entity.update(cx, |app, cx| {
        assert!(!app.active_tab().unwrap().stashes.is_empty());
        app.preview_stash_diff("stash@{0}", cx);
    });
    cx.run_until_parked();
    app_entity.update(cx, |app, cx| {
        app.clear_all_stashes(cx);
    });
    cx.run_until_parked();
    assert!(app_entity.read_with(cx, |app, _| app.active_tab().unwrap().stashes.is_empty()));

    // 4. Cherry-pick + Revert + Remote Fetch / Pull / Push / Sync / Batch Fetch
    app_entity.update(cx, |app, cx| {
        app.cherry_pick_with_options(side_sha, false, true, cx);
    });
    cx.run_until_parked();
    assert!(repo.root().join("src/side.rs").exists());

    let cp_head = repo
        .log(&LogQuery {
            max_count: 1,
            ..Default::default()
        })
        .unwrap()[0]
        .hash
        .clone();
    app_entity.update(cx, |app, cx| {
        app.revert_commit_with_options(&cp_head, false, cx);
    });
    cx.run_until_parked();
    assert!(!repo.root().join("src/side.rs").exists());

    app_entity.update(cx, |app, cx| {
        app.push_default(cx);
    });
    cx.run_until_parked();
    app_entity.update(cx, |app, cx| {
        app.fetch_all(cx);
        app.fetch_all_open_repos(cx);
        app.pull_default(Some(PullMode::FastForwardOnly), cx);
        app.sync_repo(cx);
    });
    cx.run_until_parked();

    // 5. Index flags: assume-unchanged & skip-worktree toggle cleanly
    app_entity.update(cx, |app, cx| {
        app.select_file("src/main.rs".into(), false, cx);
        app.set_assume_unchanged_selected(true, cx);
    });
    cx.run_until_parked();
    app_entity.update(cx, |app, cx| {
        app.set_assume_unchanged_selected(false, cx);
        app.set_skip_worktree_selected(true, cx);
    });
    cx.run_until_parked();
    app_entity.update(cx, |app, cx| {
        app.set_skip_worktree_selected(false, cx);
    });
    cx.run_until_parked();

    // 6. Compare Refs + Commit Inspector + Reveal Commit in Log
    app_entity.update(cx, |app, cx| {
        app.run_compare_refs(first_sha.to_string(), side_sha.to_string(), cx);
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    app_entity.read_with(cx, |app, _| {
        assert!(matches!(
            app.active_tab().unwrap().special_view,
            ActiveSpecialView::CompareDiff { .. }
        ));
    });
    app_entity.update(cx, |app, cx| {
        app.inspect_commit_popup(side_sha.to_string(), cx);
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.draw(cx).clear(cx);
    });
    app_entity.update(cx, |app, cx| {
        app.reveal_commit_in_log(side_sha.to_string(), cx);
    });
    cx.run_until_parked();
}
