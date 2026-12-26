use super::common::{click_selector, create_repo_with_files, init_app};
use crate::git::{FetchOptions, PushOptions};
use gpui_kit::{Modifiers, TestAppContext};
use std::process::Command;
use tempfile::TempDir;

#[gpui_kit::test]
fn test_branches_collapsible_tree_defaults_and_section_toggles(cx: &mut TestAppContext) {
    let (repo_dir, repo) = create_repo_with_files(&["src/main.rs"]);
    let bare_dir = TempDir::new().unwrap();
    let bare_status = Command::new(repo.runner().git_executable())
        .args(["init", "--bare"])
        .arg(bare_dir.path())
        .status()
        .unwrap();
    assert!(bare_status.success());

    repo.add_remote("origin", &bare_dir.path().display().to_string()).unwrap();
    repo.create_branch("feat-local", None, false).unwrap();
    repo.create_branch("feature/one", None, false).unwrap();
    repo.create_branch("feature/two", None, false).unwrap();
    repo.create_tag("v0.2.0", None, Some("release 0.2.0")).unwrap();
    for br in ["main", "feature/one", "feature/two"] {
        repo.push(&PushOptions {
            remote: Some("origin".into()),
            refspec: Some(br.into()),
            set_upstream: br == "main",
            ..Default::default()
        })
        .unwrap();
    }
    repo.fetch(&FetchOptions { remote: Some("origin".into()), ..Default::default() }).unwrap();

    let (_settings_dir, app_entity, mut vcx) = init_app(cx, Some(repo_dir.path().to_path_buf()));

    assert!(vcx.debug_bounds("br-sec-local").is_some());
    assert!(vcx.debug_bounds("br-sec-remote-origin").is_some());
    assert!(vcx.debug_bounds("br-sec-tags").is_some());
    assert!(vcx.debug_bounds("lbr-0").is_some());
    assert!(vcx.debug_bounds("br-folder-local-feature").is_some());
    app_entity.read_with(&vcx, |app, _| {
        let tab = app.active_tab().unwrap();
        assert!(!tab.branches_expanded_folders.contains("local:feature"));
        assert!(!tab.branches_expanded_remotes.contains("origin"));
    });
    assert!(vcx.debug_bounds("rbr-0").is_none(), "Remote section must be collapsed by default");
    assert!(vcx.debug_bounds("tag-0").is_none(), "Tags section must be collapsed by default");

    click_selector(&mut vcx, "br-sec-remote-origin", Modifiers::default());
    app_entity.read_with(&vcx, |app, _| {
        let tab = app.active_tab().unwrap();
        assert!(tab.branches_expanded_remotes.contains("origin"));
        assert!(!tab.branches_expanded_folders.contains("remote:origin:feature"));
    });
    assert!(vcx.debug_bounds("br-folder-remote-origin-feature").is_some());
    assert!(vcx.debug_bounds("rbr-0").is_some());

    click_selector(&mut vcx, "br-sec-tags", Modifiers::default());
    app_entity.read_with(&vcx, |app, _| {
        assert!(app.active_tab().unwrap().branches_tags_expanded);
    });
    assert!(vcx.debug_bounds("tag-0").is_some());

    click_selector(&mut vcx, "br-sec-local", Modifiers::default());
    app_entity.read_with(&vcx, |app, _| {
        assert!(!app.active_tab().unwrap().branches_local_expanded);
    });
    assert!(vcx.debug_bounds("lbr-0").is_none());
    assert!(vcx.debug_bounds("rbr-0").is_some());
    assert!(vcx.debug_bounds("tag-0").is_some());

    click_selector(&mut vcx, "br-sec-local", Modifiers::default());
    assert!(vcx.debug_bounds("lbr-0").is_some());
}

#[gpui_kit::test]
fn test_tags_sorted_newest_first_by_creator_timestamp(cx: &mut TestAppContext) {
    let (repo_dir, repo) = create_repo_with_files(&["src/main.rs"]);
    let git_exe = repo.runner().git_executable().to_path_buf();
    let create_dated_tag = |name: &str, iso_date: &str| {
        let status = Command::new(&git_exe)
            .args(["tag", "-a", name, "-m", name])
            .current_dir(repo.root())
            .env("GIT_COMMITTER_DATE", iso_date)
            .env("GIT_AUTHOR_DATE", iso_date)
            .status()
            .unwrap();
        assert!(status.success(), "failed to create dated tag {name}");
    };

    create_dated_tag("zeta-oldest", "2024-01-10T09:00:00Z");
    create_dated_tag("mid-morning", "2026-06-15T08:00:00Z");
    create_dated_tag("alpha-newest", "2026-06-15T18:30:00Z");
    create_dated_tag("rel-old", "2025-02-01T10:00:00Z");
    create_dated_tag("rel-new", "2026-09-01T10:00:00Z");

    repo.config_set_local("pathfinder.tagGrouping.groupPatterns", r"releases:refs/tags/rel-(?<name>.*)").unwrap();

    let listed: Vec<String> = repo.list_tags().unwrap().into_iter().map(|t| t.name).collect();
    assert_eq!(listed, vec!["rel-new", "alpha-newest", "mid-morning", "rel-old", "zeta-oldest"]);

    let (_settings_dir, app_entity, mut vcx) = init_app(cx, Some(repo_dir.path().to_path_buf()));
    click_selector(&mut vcx, "br-sec-tags", Modifiers::default());
    click_selector(&mut vcx, "br-folder-tag-pattern-0-releases", Modifiers::default());

    app_entity.update(&mut vcx, |app, _| {
        let cat = app.catalog.clone();
        let (rows, _, _) = app.active_tab_mut().unwrap().get_filtered_branches("", false, &cat);
        let tag_rows: Vec<(usize, String)> = rows
            .iter()
            .filter_map(|r| match r {
                crate::state::BranchListRow::Tag { name, depth, .. } => Some((*depth, name.clone())),
                _ => None,
            })
            .collect();
        assert_eq!(
            tag_rows,
            vec![
                (1, "rel-new".to_string()),
                (1, "rel-old".to_string()),
                (0, "alpha-newest".to_string()),
                (0, "mid-morning".to_string()),
                (0, "zeta-oldest".to_string()),
            ]
        );
    });
}
