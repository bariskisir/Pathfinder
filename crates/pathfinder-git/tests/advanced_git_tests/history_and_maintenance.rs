use crate::common::write_and_commit;
use crate::make_repo;
use pathfinder_git::{
    GitCommandSpec, GitRepository, InvestigateMode, InvestigateQuery, MergeMode, OutputLog,
    SystemGitRunner,
};
use pretty_assertions::assert_eq;
use std::fs;
use tempfile::TempDir;

#[test]
fn investigate_line_range_text_and_regex() {
    let (_dir, repo) = make_repo();
    write_and_commit(
        &repo,
        "src/demo.rs",
        "fn first() -> i32 {\n    1\n}\n\nfn second() -> i32 {\n    2\n}\n",
        "initial demo",
    );
    write_and_commit(
        &repo,
        "src/demo.rs",
        "fn first() -> i32 {\n    10\n}\n\nfn second() -> i32 {\n    2\n}\n",
        "update first",
    );
    write_and_commit(
        &repo,
        "src/demo.rs",
        "fn first() -> i32 {\n    10\n}\n\nfn second() -> i32 {\n    200\n}\n",
        "update second",
    );

    let line_res = repo
        .investigate(&InvestigateQuery {
            path: "src/demo.rs".to_string(),
            mode: InvestigateMode::LineRange,
            start_line: Some(1),
            end_line: Some(3),
            max_count: 20,
            ..InvestigateQuery::default()
        })
        .expect("line range investigate");
    assert_eq!(line_res.entries.len(), 2);
    assert_eq!(line_res.entries[0].subject, "update first");

    let text_res = repo
        .investigate(&InvestigateQuery {
            path: "src/demo.rs".to_string(),
            mode: InvestigateMode::Text,
            search: "200".to_string(),
            max_count: 20,
            ..InvestigateQuery::default()
        })
        .expect("text investigate");
    assert_eq!(text_res.entries.len(), 1);
    assert_eq!(text_res.entries[0].subject, "update second");

    let regex_res = repo
        .investigate(&InvestigateQuery {
            path: "src/demo.rs".to_string(),
            mode: InvestigateMode::Regex,
            search: r"^\s*(10|200)$".to_string(),
            max_count: 20,
            ..InvestigateQuery::default()
        })
        .expect("regex investigate");
    assert_eq!(regex_res.entries.len(), 2);
}

#[test]
fn executable_bit_version_and_config_with_origin() {
    let (_dir, repo) = make_repo();
    write_and_commit(&repo, "script.sh", "#!/bin/sh\necho hi\n", "add script");

    repo.set_executable_flag("script.sh", true).expect("set +x");
    let stage_on = repo
        .runner()
        .run(&GitCommandSpec::new(
            repo.root(),
            ["ls-files", "--stage", "script.sh"],
        ))
        .expect("ls-files +x");
    assert!(stage_on.stdout_lossy().starts_with("100755 "));

    repo.set_executable_flag("script.sh", false)
        .expect("set -x");
    let stage_off = repo
        .runner()
        .run(&GitCommandSpec::new(
            repo.root(),
            ["ls-files", "--stage", "script.sh"],
        ))
        .expect("ls-files -x");
    assert!(stage_off.stdout_lossy().starts_with("100644 "));

    let version = repo.git_version_output().expect("git version");
    assert!(version.contains("git version"));
    let lfs_out = repo.git_lfs_version_output().expect("git lfs version");
    assert!(!lfs_out.trim().is_empty());

    let origins = repo
        .git_config_list_with_origin()
        .expect("config list with origin");
    assert!(
        origins
            .iter()
            .any(|e| e.key == "user.email" && e.value == "tester@pathfinder.dev")
    );
}

#[test]
fn merge_commit_parent_hashes_and_mainline_revert() {
    let (_dir, repo) = make_repo();
    write_and_commit(&repo, "base.txt", "base\n", "base");
    repo.create_branch("feature", Some("HEAD"), true)
        .expect("create feature");
    write_and_commit(&repo, "feat.txt", "from feature\n", "feature commit");
    repo.checkout("main").expect("checkout main");
    write_and_commit(&repo, "main.txt", "from main\n", "main commit");
    repo.merge("feature", MergeMode::NoFastForward, false)
        .expect("merge feature");

    let head_sha = repo
        .runner()
        .run(&GitCommandSpec::new(repo.root(), ["rev-parse", "HEAD"]))
        .expect("head sha")
        .stdout_lossy()
        .trim()
        .to_string();
    let parents = repo.commit_parent_hashes(&head_sha).expect("parent hashes");
    assert_eq!(parents.len(), 2);

    repo.revert_commit_with_mainline(&head_sha, 1, false)
        .expect("revert merge mainline 1");
    assert!(!repo.root().join("feat.txt").exists());
    assert!(repo.root().join("main.txt").exists());
}

#[test]
fn rebase_branch_onto_head_modify_step_and_split() {
    let (_dir, repo) = make_repo();
    let _c0 = write_and_commit(&repo, "a.txt", "0\n", "root");
    repo.create_branch("topic", Some("HEAD"), true)
        .expect("create topic");
    let _t1 = write_and_commit(&repo, "t1.txt", "one\n", "topic one");
    let _t2 = write_and_commit(&repo, "t2.txt", "two\n", "topic two");

    repo.checkout("main").expect("checkout main");
    write_and_commit(&repo, "m1.txt", "main one\n", "main advance");

    repo.rebase_branch_onto_head("topic", false)
        .expect("rebase topic onto head");
    assert!(repo.root().join("m1.txt").exists());
    assert!(repo.root().join("t1.txt").exists());
    assert!(repo.root().join("t2.txt").exists());

    // Prepare a 3-commit linear history on main so start_modify_commit + rebase_step pause & step.
    repo.checkout("main").expect("back to main");
    let edit_sha = write_and_commit(&repo, "x.txt", "1\n", "first edit target");
    write_and_commit(&repo, "y.txt", "2\n", "second commit");
    write_and_commit(&repo, "z.txt", "3\n", "third commit");

    repo.start_modify_commit(&edit_sha)
        .expect("start modify pauses at first edit target");
    assert!(repo.git_dir().join("rebase-merge").exists());

    // Step advances past second commit and pauses before third commit.
    let still_active = repo.rebase_step().expect("first step");
    assert!(still_active);
    let still_active_2 = repo.rebase_step().expect("second step completes");
    assert!(!still_active_2);
    assert!(!repo.git_dir().join("rebase-merge").exists());

    // Now test start_split_commit on the tip commit (resets tip commit changes into working tree).
    let split_sha = write_and_commit(&repo, "split.txt", "split content\n", "split me");
    repo.start_split_commit(&split_sha)
        .expect("start split commit");
    assert!(repo.git_dir().join("rebase-merge").exists());
    assert!(!repo.status(false).expect("status").entries.is_empty());
    repo.stage_files(&["split.txt".to_string()])
        .expect("stage split file");
    repo.runner()
        .run(&GitCommandSpec::new(
            repo.root(),
            ["commit", "-m", "split part 1"],
        ))
        .expect("commit split part");
    repo.rebase_continue().expect("finish split rebase");
    assert!(!repo.git_dir().join("rebase-merge").exists());
}

#[test]
fn shallow_deepen_unshallow_published_subtree_and_submodule_ops() {
    let (_upstream_dir, upstream) = make_repo();
    write_and_commit(&upstream, "f.txt", "v1\n", "c1");
    write_and_commit(&upstream, "f.txt", "v2\n", "c2");
    write_and_commit(&upstream, "f.txt", "v3\n", "c3");

    let bare_dir = TempDir::new().expect("bare dir");
    let bare_runner = SystemGitRunner::new(None, OutputLog::new());
    bare_runner
        .run(&GitCommandSpec::new(
            bare_dir.path(),
            ["clone", "--bare", &upstream.root().to_string_lossy(), "."],
        ))
        .expect("bare clone");

    let file_url = format!(
        "file:///{}",
        bare_dir
            .path()
            .to_string_lossy()
            .replace('\\', "/")
            .trim_start_matches('/')
    );
    let clone_dir = TempDir::new().expect("shallow clone dir");
    bare_runner
        .run(&GitCommandSpec::new(
            clone_dir.path(),
            ["clone", "--depth=1", &file_url, "."],
        ))
        .expect("shallow clone");
    let shallow_repo =
        GitRepository::open(clone_dir.path(), bare_runner).expect("open shallow repo");

    assert!(shallow_repo.is_shallow_repo().expect("is shallow"));
    let head = shallow_repo
        .runner()
        .run(&GitCommandSpec::new(
            shallow_repo.root(),
            ["rev-parse", "HEAD"],
        ))
        .expect("resolve head")
        .stdout_lossy()
        .trim()
        .to_string();
    assert!(
        shallow_repo
            .is_commit_published(&head)
            .expect("published check")
    );

    shallow_repo
        .fetch_deepen(Some("origin"), 1)
        .expect("deepen by 1");
    assert!(shallow_repo.is_shallow_repo().expect("still shallow"));
    shallow_repo
        .fetch_unshallow(Some("origin"))
        .expect("unshallow");
    assert!(!shallow_repo.is_shallow_repo().expect("now full"));

    // Local unpushed commit is not published.
    let local_sha = write_and_commit(&shallow_repo, "local.txt", "hi\n", "local only");
    assert!(
        !shallow_repo
            .is_commit_published(&local_sha)
            .expect("unpublished check")
    );

    // Subtree discovery + reset check.
    let (_sub_dir, sub_src) = make_repo();
    let s1 = write_and_commit(&sub_src, "mod.txt", "lib1\n", "lib v1");
    let _s2 = write_and_commit(&sub_src, "mod.txt", "lib2\n", "lib v2");
    fs::create_dir_all(shallow_repo.root().join("vendor")).expect("mkdir vendor");
    shallow_repo
        .runner()
        .run(&GitCommandSpec::new(
            shallow_repo.root(),
            ["fetch", &sub_src.root().to_string_lossy(), "main"],
        ))
        .expect("fetch sub_src");
    shallow_repo
        .runner()
        .run(&GitCommandSpec::new(
            shallow_repo.root(),
            [
                "commit",
                "--allow-empty",
                "-m",
                "Import subtree\n\ngit-subtree-dir: vendor\ngit-subtree-split: 0000000",
            ],
        ))
        .expect("record subtree trailer");
    let trees = shallow_repo.list_subtrees().expect("list subtrees");
    assert_eq!(trees.len(), 1);
    assert_eq!(trees[0].prefix, "vendor");

    shallow_repo
        .subtree_reset("vendor", &s1)
        .expect("subtree reset");
    let reset_content =
        fs::read_to_string(shallow_repo.root().join("vendor/mod.txt")).expect("read vendor file");
    assert_eq!(reset_content.replace("\r\n", "\n"), "lib1\n");

    // Submodule active/changes helper check.
    shallow_repo
        .set_submodule_active("deps/foo", true)
        .expect("set submodule active");
    let active_val = shallow_repo
        .config_get("submodule.deps/foo.active")
        .expect("config get");
    assert_eq!(active_val.as_deref(), Some("true"));
    assert!(
        shallow_repo
            .list_submodule_changes(None)
            .expect("list submodule changes")
            .is_empty()
    );
}
