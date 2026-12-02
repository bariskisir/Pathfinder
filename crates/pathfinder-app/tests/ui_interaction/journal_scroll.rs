use super::common::{draw, init_app};
use gpui_kit::{ScrollStrategy, TestAppContext};
use pathfinder_git::{GitRepository, OutputLog, SystemGitRunner};
use std::collections::HashSet;
use std::io::Write;
use std::process::{Command, Stdio};
use tempfile::TempDir;

fn create_repo_with_many_commits(count: usize) -> (TempDir, GitRepository) {
    let dir = TempDir::new().unwrap();
    let runner = SystemGitRunner::new(None, OutputLog::new());
    let repo = GitRepository::init(dir.path(), Some("main"), runner).unwrap();
    repo.config_set_local("user.name", "Journal Tester")
        .unwrap();
    repo.config_set_local("user.email", "tester@pathfinder.dev")
        .unwrap();

    let mut fi = String::new();
    for i in 1..=count {
        let payload = format!("pub const REV: usize = {i};\n");
        let msg = format!("journal commit #{i}");
        fi.push_str(&format!(
            "commit refs/heads/main\nmark :{i}\ncommitter Journal Tester <tester@pathfinder.dev> {} +0000\ndata {}\n{msg}\nM 100644 inline src/rev.rs\ndata {}\n{payload}\n",
            1_700_000_000 + i * 60,
            msg.len(),
            payload.len()
        ));
    }
    fi.push_str("done\n");

    let mut child = Command::new(repo.runner().git_executable())
        .current_dir(dir.path())
        .args(["fast-import", "--quiet"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(fi.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(
        out.status.success(),
        "fast-import failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    repo.checkout("main").unwrap();
    (dir, repo)
}

#[gpui_kit::test]
fn test_journal_infinite_scroll_loads_beyond_30_commits(cx: &mut TestAppContext) {
    let (repo_dir, _repo) = create_repo_with_many_commits(115);
    let (_settings_dir, app_entity, mut vcx) = init_app(cx, Some(repo_dir.path().to_path_buf()));

    // Initial render fills the visible viewport (30 or 60 on tall windows) without loading all 115.
    let initial_len = app_entity.read_with(&vcx, |app, _| {
        let tab = app.active_tab().unwrap();
        assert!(tab.journal.len() >= 30 && tab.journal.len() <= 60);
        assert!(tab.journal_has_more);
        tab.journal.len()
    });

    // Scroll down near the bottom -> automatically loads the next 30-commit page
    app_entity.update(&mut vcx, |app, cx| {
        let tab = app.active_tab().unwrap();
        tab.journal_scroll_handle
            .scroll_to_item(initial_len.saturating_sub(2), ScrollStrategy::Bottom);
        cx.notify();
    });
    draw(&mut vcx);
    vcx.run_until_parked();
    draw(&mut vcx);

    let after_scroll_len = app_entity.read_with(&vcx, |app, _| {
        let tab = app.active_tab().unwrap();
        assert_eq!(tab.journal.len(), initial_len + 30);
        assert!(tab.journal_has_more);
        let unique: HashSet<&str> = tab.journal.iter().map(|r| r.commit.hash.as_str()).collect();
        assert_eq!(unique.len(), tab.journal.len());
        tab.journal.len()
    });

    // Keep scrolling to the bottom until all 115 commits are loaded
    for _ in 0..3 {
        let (len, has_more) = app_entity.read_with(&vcx, |app, _| {
            let tab = app.active_tab().unwrap();
            (tab.journal.len(), tab.journal_has_more)
        });
        if !has_more {
            break;
        }
        app_entity.update(&mut vcx, |app, cx| {
            let tab = app.active_tab().unwrap();
            tab.journal_scroll_handle
                .scroll_to_item(len.saturating_sub(2), ScrollStrategy::Bottom);
            cx.notify();
        });
        draw(&mut vcx);
        vcx.run_until_parked();
        draw(&mut vcx);
    }

    app_entity.read_with(&vcx, |app, _| {
        let tab = app.active_tab().unwrap();
        assert!(after_scroll_len > initial_len);
        assert_eq!(tab.journal.len(), 115);
        assert!(!tab.journal_has_more);
        assert_eq!(tab.journal[114].commit.subject, "journal commit #1");
    });
}
