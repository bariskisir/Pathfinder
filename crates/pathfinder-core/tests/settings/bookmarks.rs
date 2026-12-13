use pathfinder_core::AppSettings;
use pathfinder_core::LayoutRatios;
use pathfinder_core::PaneVisibility;
use pathfinder_core::TableColumnWidths;
use pretty_assertions::assert_eq;
use std::path::Path;
use std::path::PathBuf;

#[test]
fn recent_repositories_are_bounded_and_retain_favorites() {
    let mut settings = AppSettings::default();
    for index in 0..55 {
        settings.register_repo(PathBuf::from(format!("/repos/repo-{index:02}")));
    }

    assert_eq!(settings.recent_repos.len(), 50);
    assert_eq!(
        settings.recent_repos.first().unwrap().path,
        PathBuf::from("/repos/repo-05")
    );

    let favorite = settings.recent_repos[0].path.clone();
    assert!(settings.toggle_favorite(&favorite));

    for index in 55..70 {
        settings.register_repo(PathBuf::from(format!("/repos/repo-{index:02}")));
    }

    assert_eq!(settings.recent_repos.len(), 50);
    assert!(
        settings
            .recent_repos
            .iter()
            .any(|repo| repo.path == favorite && repo.favorite)
    );
}

#[test]
fn repository_group_lifecycle_reassigns_members_and_protects_default_group() {
    let mut settings = AppSettings::default();
    let repo = PathBuf::from("/repos/alpha");

    settings.add_repo_group("  Clients  ");
    settings.add_repo_group("Clients");
    settings.add_repo_group("   ");
    settings.register_repo(repo.clone());
    settings.assign_repo_group(&repo, "Clients");

    assert!(
        settings
            .repo_groups
            .iter()
            .any(|group| group.name == "Clients")
    );
    assert_eq!(settings.recent_repos[0].group.as_deref(), Some("Clients"));

    settings.toggle_repo_group("Clients");
    assert!(
        !settings
            .repo_groups
            .iter()
            .find(|group| group.name == "Clients")
            .unwrap()
            .expanded
    );

    settings.remove_repo_group("Repositories");
    assert!(
        settings
            .repo_groups
            .iter()
            .any(|group| group.name == "Repositories")
    );

    settings.remove_repo_group("Clients");
    assert!(
        !settings
            .repo_groups
            .iter()
            .any(|group| group.name == "Clients")
    );
    assert_eq!(
        settings.recent_repos[0].group.as_deref(),
        Some("Repositories")
    );
}

#[test]
fn active_repository_selection_keeps_single_open_tab_and_bookmark() {
    let mut settings = AppSettings::default();
    let first = PathBuf::from("/repos/first");
    let second = PathBuf::from("/repos/second");

    settings.set_active_open_repo(first.clone());
    settings.set_active_open_repo(second.clone());

    assert_eq!(settings.open_tabs, vec![second.clone()]);
    assert_eq!(settings.recent_repos.len(), 2);
    assert!(
        settings
            .recent_repos
            .iter()
            .any(|bookmark| bookmark.path == first)
    );
    assert!(
        settings
            .recent_repos
            .iter()
            .any(|bookmark| bookmark.path == second)
    );
}

#[test]
fn rename_rejects_empty_names_and_removal_clears_tabs() {
    let mut settings = AppSettings::default();
    let repo = PathBuf::from("/repos/alpha");
    settings.set_active_open_repo(repo.clone());

    assert!(settings.rename_repo(&repo, "  Alpha  "));
    assert_eq!(settings.recent_repos[0].name, "Alpha");
    assert!(!settings.rename_repo(&repo, "   "));
    assert!(!settings.rename_repo(Path::new("/repos/unknown"), "Nope"));

    settings.remove_repo(&repo);
    assert!(settings.recent_repos.is_empty());
    assert!(settings.open_tabs.is_empty());
}

#[test]
fn commit_message_history_is_deduplicated_newest_first_and_bounded() {
    let mut settings = AppSettings::default();
    for index in 0..30 {
        settings.record_commit_message(&format!("commit {index:02}"));
    }

    assert_eq!(settings.recent_commit_messages.len(), 25);
    assert_eq!(settings.recent_commit_messages[0], "commit 29");
    assert_eq!(settings.recent_commit_messages[24], "commit 05");

    settings.record_commit_message("  commit 10  ");
    assert_eq!(settings.recent_commit_messages[0], "commit 10");
    assert_eq!(
        settings
            .recent_commit_messages
            .iter()
            .filter(|message| *message == "commit 10")
            .count(),
        1
    );

    settings.record_commit_message("   ");
    assert_eq!(settings.recent_commit_messages.len(), 25);
}

#[test]
fn reset_layout_restores_default_pane_ratios_and_columns() {
    let mut settings = AppSettings::default();
    settings.pane_visibility.output = true;
    settings.layout_ratios.left_sidebar_px = 999.0;
    settings.column_widths.files_name_px = 999.0;

    settings.reset_layout();

    assert_eq!(settings.pane_visibility, PaneVisibility::default());
    assert_eq!(settings.layout_ratios, LayoutRatios::default());
    assert_eq!(settings.column_widths, TableColumnWidths::default());
}
