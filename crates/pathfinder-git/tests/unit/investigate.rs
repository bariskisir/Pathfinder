use super::*;
use crate::runner::SystemGitRunner;
use pretty_assertions::assert_eq;
use tempfile::TempDir;

#[test]
fn parses_structured_investigate_records() {
    let raw = "\x1eaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\x1faaaaaaa\x1fAlice\x1f1700000000\x1f2023-11-14T22:13:20Z\x1fInitial change\x1f\ndiff --git a/src/lib.rs b/src/lib.rs\n+fn demo() {}\n\x1ebbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\x1fbbbbbbb\x1fBob\x1f1700000100\x1f2023-11-14T22:15:00Z\x1fUpdate\x1f\n@@ -1 +1 @@\n-old\n+new\n";
    let entries = parse_investigate_output(raw);
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].short_hash, "aaaaaaa");
    assert_eq!(entries[0].author, "Alice");
    assert_eq!(entries[0].author_timestamp, 1_700_000_000);
    assert_eq!(entries[0].subject, "Initial change");
    assert!(entries[0].patch.contains("+fn demo() {}"));
    assert_eq!(entries[1].short_hash, "bbbbbbb");
    assert!(entries[1].patch.contains("+new"));
}

#[test]
fn validates_empty_inputs_before_running_git() {
    let dir = TempDir::new().expect("tempdir");
    let repo = GitRepository::init(dir.path(), Some("main"), SystemGitRunner::default())
        .expect("init repo");

    let missing_path = repo.investigate(&InvestigateQuery {
        path: String::new(),
        mode: InvestigateMode::LineRange,
        start_line: Some(1),
        end_line: Some(5),
        ..InvestigateQuery::default()
    });
    assert!(matches!(missing_path, Err(GitError::InvalidInput(_))));

    let missing_symbol = repo.investigate(&InvestigateQuery {
        path: "src/main.rs".to_string(),
        mode: InvestigateMode::Symbol,
        symbol: "   ".to_string(),
        ..InvestigateQuery::default()
    });
    assert!(matches!(missing_symbol, Err(GitError::InvalidInput(_))));

    let missing_text = repo.investigate(&InvestigateQuery {
        path: String::new(),
        mode: InvestigateMode::Text,
        search: String::new(),
        ..InvestigateQuery::default()
    });
    assert!(matches!(missing_text, Err(GitError::InvalidInput(_))));
}
