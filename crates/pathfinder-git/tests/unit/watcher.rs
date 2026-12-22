use super::*;

#[test]
fn filters_high_churn_build_and_git_internal_paths() {
    let root = Path::new("/repo");
    for noisy in [
        "/repo/node_modules/pkg/index.js",
        "/repo/target/debug/build.o",
        "/repo/packages/web/.next/cache/chunk.js",
        "/repo/.git/objects/aa/123456",
        "/repo/.git/logs/HEAD",
        "/repo/.git/index.lock",
    ] {
        assert!(!is_relevant_repo_path(root, Path::new(noisy)), "{noisy}");
    }
    for relevant in [
        "/repo/src/main.rs",
        "/repo/.git/HEAD",
        "/repo/.git/index",
        "/repo/.git/refs/heads/main",
        "/repo/.git/CHERRY_PICK_HEAD",
        "/repo/.git/rebase-merge/git-rebase-todo",
    ] {
        assert!(
            is_relevant_repo_path(root, Path::new(relevant)),
            "{relevant}"
        );
    }
}
