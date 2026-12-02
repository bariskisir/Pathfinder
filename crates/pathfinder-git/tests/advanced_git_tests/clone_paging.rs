use crate::common::write_and_commit;
use crate::make_repo;
use pathfinder_git::{
    CloneDestStatus, CloneOptions, GitCommandSpec, GitRepository, LogQuery, derive_repo_dir_name,
    validate_clone_destination,
};
use std::fs;
use tempfile::TempDir;

#[test]
fn test_clone_options_helpers_validation_and_dynamic_100_commit_paging() {
    // 1. Directory name derivation from SSH, HTTPS, trailing slashes, and local paths
    assert_eq!(
        derive_repo_dir_name("git@ssh.bitbucket.org:bariskisir/testfinder.git"),
        "testfinder"
    );
    assert_eq!(
        derive_repo_dir_name("https://bitbucket.org/bariskisir/testfinder.git"),
        "testfinder"
    );
    assert_eq!(
        derive_repo_dir_name("https://github.com/bariskisir/pathfinder/"),
        "pathfinder"
    );
    assert_eq!(
        derive_repo_dir_name(r"C:\Users\white\main\gitrepos\testfinder\"),
        "testfinder"
    );
    assert_eq!(derive_repo_dir_name("   "), "");

    // 2. Destination directory validation
    let work = TempDir::new().unwrap();
    let fresh = work.path().join("new_clone");
    assert_eq!(validate_clone_destination(&fresh), CloneDestStatus::Ready);

    let empty_dir = work.path().join("empty_dir");
    fs::create_dir_all(&empty_dir).unwrap();
    assert_eq!(
        validate_clone_destination(&empty_dir),
        CloneDestStatus::Ready
    );

    let non_empty = work.path().join("non_empty");
    fs::create_dir_all(&non_empty).unwrap();
    fs::write(non_empty.join("README.md"), "occupied").unwrap();
    assert_eq!(
        validate_clone_destination(&non_empty),
        CloneDestStatus::NonEmptyDir
    );

    let (src_dir, src_repo) = make_repo();
    assert_eq!(
        validate_clone_destination(src_dir.path()),
        CloneDestStatus::ExistingGitRepo
    );

    // 3. Multi-branch bare remote + list_remote_branches_for_url + single-branch shallow clone
    write_and_commit(&src_repo, "a.txt", "1\n", "c1");
    write_and_commit(&src_repo, "a.txt", "2\n", "c2");
    src_repo.create_branch("dev", None, true).unwrap();
    write_and_commit(&src_repo, "dev.txt", "dev\n", "dev commit");
    src_repo.checkout("main").unwrap();

    let bare = TempDir::new().unwrap();
    src_repo
        .runner()
        .run(&GitCommandSpec::new(bare.path(), ["init", "--bare"]))
        .unwrap();
    let bare_url = bare.path().to_str().unwrap().to_string();
    src_repo.add_remote("origin", &bare_url).unwrap();
    src_repo
        .runner()
        .run(&GitCommandSpec::new(
            src_repo.root(),
            ["push", "--all", "origin"],
        ))
        .unwrap();

    let remote_branches =
        GitRepository::list_remote_branches_for_url(&bare_url, src_repo.runner()).unwrap();
    assert!(remote_branches.contains(&"main".to_string()));
    assert!(remote_branches.contains(&"dev".to_string()));

    let shallow_dest = work.path().join("shallow_dev");
    let cloned = GitRepository::clone_repo(
        &bare_url,
        &shallow_dest,
        &CloneOptions {
            branch: Some("dev".into()),
            depth: Some(1),
            recursive_submodules: true,
            fetch_all_heads_and_tags: false,
            partial_blob_limit: None,
        },
        src_repo.runner().clone(),
    )
    .unwrap();
    assert!(cloned.root().join("dev.txt").is_file());
    let cloned_log = cloned
        .log(&LogQuery {
            max_count: 20,
            all_refs: true,
            ..Default::default()
        })
        .unwrap();
    assert_eq!(
        cloned_log.len(),
        1,
        "depth=1 single-branch clone must have 1 commit"
    );

    // 4. Dynamic 100-commit bounded paging (`log_page`) over a 235-commit repo
    let (_big_dir, big_repo) = make_repo();
    let mut import_data = String::new();
    for i in 1..=235usize {
        let payload = format!("line {i}\n");
        import_data.push_str(&format!(
            "commit refs/heads/main\nmark :{i}\ncommitter Pager <p@dev.io> {} +0000\ndata {}\ncommit #{i}\nM 100644 inline f.txt\ndata {}\n{payload}\n",
            1_700_000_000 + i * 10,
            format!("commit #{i}").len(),
            payload.len()
        ));
    }
    let mut child = std::process::Command::new(big_repo.runner().git_executable())
        .args(["fast-import", "--quiet"])
        .current_dir(big_repo.root())
        .stdin(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    std::io::Write::write_all(child.stdin.as_mut().unwrap(), import_data.as_bytes()).unwrap();
    drop(child.stdin.take());
    assert!(child.wait().unwrap().success());

    let (p1, more1) = big_repo
        .log_page(
            &LogQuery {
                all_refs: true,
                skip: 0,
                ..Default::default()
            },
            100,
        )
        .unwrap();
    assert_eq!(p1.len(), 100);
    assert!(more1);
    assert_eq!(p1[0].subject, "commit #235");

    let (p2, more2) = big_repo
        .log_page(
            &LogQuery {
                all_refs: true,
                skip: 100,
                ..Default::default()
            },
            100,
        )
        .unwrap();
    assert_eq!(p2.len(), 100);
    assert!(more2);
    assert_eq!(p2[0].subject, "commit #135");

    let (p3, more3) = big_repo
        .log_page(
            &LogQuery {
                all_refs: true,
                skip: 200,
                ..Default::default()
            },
            100,
        )
        .unwrap();
    assert_eq!(p3.len(), 35);
    assert!(!more3);
    assert_eq!(p3[0].subject, "commit #35");
    assert_eq!(p3[34].subject, "commit #1");
}
