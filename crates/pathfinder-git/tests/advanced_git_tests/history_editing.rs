use crate::common::write_and_commit;
use crate::make_repo;
use pathfinder_git::{GitCommandSpec, LogQuery};
use tempfile::TempDir;

#[test]
fn test_history_editing_edit_message_author_squash_and_push_upto() {
    let (_d, repo) = make_repo();
    let _c1 = write_and_commit(&repo, "f1.txt", "one\n", "commit one");
    let c2 = write_and_commit(&repo, "f2.txt", "two\n", "commit two");
    let _c3 = write_and_commit(&repo, "f3.txt", "three\n", "commit three");

    // 1. Edit message of HEAD
    repo.edit_commit_message("HEAD", "commit three edited")
        .unwrap();
    assert_eq!(
        repo.commit_full_message("HEAD").unwrap(),
        "commit three edited"
    );

    // 2. Edit message of non-HEAD ancestor commit (`c2`)
    repo.edit_commit_message(&c2, "commit two reworded")
        .unwrap();
    let log_after_reword = repo.log(&LogQuery::default()).unwrap();
    assert_eq!(log_after_reword.len(), 3);
    assert_eq!(log_after_reword[0].subject, "commit three edited");
    assert_eq!(log_after_reword[1].subject, "commit two reworded");
    assert_eq!(log_after_reword[2].subject, "commit one");

    // 3. Edit author of HEAD and of ancestor commit (`HEAD~1`)
    repo.edit_commit_author("HEAD", "Alice Dev", "alice@pathfinder.dev")
        .unwrap();
    assert_eq!(
        repo.commit_author("HEAD").unwrap(),
        ("Alice Dev".to_string(), "alice@pathfinder.dev".to_string())
    );
    let mid_sha = log_after_reword[1].hash.clone();
    repo.edit_commit_author(&mid_sha, "Bob Maintainer", "bob@pathfinder.dev")
        .unwrap();
    assert_eq!(
        repo.commit_author("HEAD~1").unwrap(),
        (
            "Bob Maintainer".to_string(),
            "bob@pathfinder.dev".to_string()
        )
    );

    // 4. Squash HEAD into its immediate parent -> 3 commits become 2, all 3 files intact
    repo.squash_commit_into_parent("HEAD", "combined two and three")
        .unwrap();
    let log_after_sq = repo.log(&LogQuery::default()).unwrap();
    assert_eq!(log_after_sq.len(), 2);
    assert_eq!(log_after_sq[0].subject, "combined two and three");
    assert!(repo.root().join("f2.txt").exists());
    assert!(repo.root().join("f3.txt").exists());

    // 5. Add two more commits and test squash_commits_to_head + push_up_to_commit
    let c4 = write_and_commit(&repo, "f4.txt", "four\n", "commit four");
    let _c5 = write_and_commit(&repo, "f5.txt", "five\n", "commit five");
    repo.squash_commits_to_head(&c4, "squashed four and five")
        .unwrap();
    let log_after_sq2 = repo.log(&LogQuery::default()).unwrap();
    assert_eq!(log_after_sq2.len(), 3);
    assert_eq!(log_after_sq2[0].subject, "squashed four and five");

    // Push ONLY up to HEAD~1 (leaving latest commit unpushed) onto a bare remote
    let bare = TempDir::new().unwrap();
    repo.runner()
        .run(&GitCommandSpec::new(bare.path(), ["init", "--bare"]))
        .unwrap();
    repo.add_remote("origin", bare.path().to_str().unwrap())
        .unwrap();
    let target_sha = log_after_sq2[1].hash.clone();
    repo.push_up_to_commit("origin", &target_sha, "main", false)
        .unwrap();

    let remote_head = repo
        .runner()
        .run(&GitCommandSpec::new(
            bare.path(),
            ["rev-parse", "refs/heads/main"],
        ))
        .unwrap()
        .stdout_lossy()
        .trim()
        .to_string();
    assert_eq!(
        remote_head, target_sha,
        "push_up_to_commit must push exact target commit, not HEAD"
    );

    // 6. Multi-commit squash: contiguous middle range (leaving latest commit intact on top)
    let c6 = write_and_commit(&repo, "f6.txt", "six\n", "commit six");
    let c7 = write_and_commit(&repo, "f7.txt", "seven\n", "commit seven");
    let _c8 = write_and_commit(&repo, "f8.txt", "eight\n", "commit eight");
    let combined = repo.combined_messages_for_commits(&[c7.clone(), c6.clone()]);
    assert_eq!(combined, "commit six\n\ncommit seven");
    repo.squash_selected_commits(&[c7, c6], "squashed six and seven")
        .unwrap();
    let log_mid = repo.log(&LogQuery::default()).unwrap();
    assert_eq!(log_mid.len(), 5);
    assert_eq!(log_mid[0].subject, "commit eight");
    assert_eq!(log_mid[1].subject, "squashed six and seven");
    assert!(repo.root().join("f6.txt").exists());
    assert!(repo.root().join("f7.txt").exists());
    assert!(repo.root().join("f8.txt").exists());

    // 7. Non-contiguous Ctrl-selected commits squash (`log_mid[1]` + new `c9`, keeping `commit eight`)
    let c9 = write_and_commit(&repo, "f9.txt", "nine\n", "commit nine");
    repo.squash_selected_commits(&[c9, log_mid[1].hash.clone()], "squashed six seven nine")
        .unwrap();
    let log_non_contig = repo.log(&LogQuery::default()).unwrap();
    assert_eq!(log_non_contig.len(), 5);
    assert_eq!(log_non_contig[0].subject, "commit eight");
    assert_eq!(log_non_contig[1].subject, "squashed six seven nine");
    assert!(repo.root().join("f9.txt").exists());
}
