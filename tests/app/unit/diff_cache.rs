use super::*;
use crate::git::{DiffOptions, DiffScope, FileDiff};
use crate::ui::views::overview_ruler::OverviewRulerModel;
use std::rc::Rc;
use std::time::{Duration, Instant};

fn sample_diff(path: &str) -> Rc<Vec<FileDiff>> {
    Rc::new(vec![FileDiff {
        old_path: path.to_string(),
        new_path: path.to_string(),
        is_binary: false,
        is_new_file: false,
        is_deleted_file: false,
        is_renamed: false,
        old_mode: None,
        new_mode: None,
        hunks: Vec::new(),
        additions: 1,
        deletions: 0,
        truncated: false,
        total_lines: 1,
        new_file_lines: None,
    }])
}

fn wt_key(rev: u64, path: &str) -> WorkingTreeDiffKey {
    WorkingTreeDiffKey {
        status_revision: rev,
        path: path.to_string(),
        requested_scope: DiffScope::WorkingTreeVsIndex,
        allow_fallback: true,
        options: DiffOptions::default(),
    }
}

fn commit_key(hash: &str, path: &str, opts: DiffOptions) -> CommitDiffKey {
    CommitDiffKey { commit_hash: hash.to_string(), path: path.to_string(), options: opts }
}

#[test]
fn neighbor_indices_radiate_five_above_and_five_below() {
    assert_eq!(neighbor_indices(20, 10, 5), vec![11, 9, 12, 8, 13, 7, 14, 6, 15, 5]);
    assert_eq!(neighbor_indices(20, 0, 5), vec![1, 2, 3, 4, 5]);
    assert_eq!(neighbor_indices(20, 19, 5), vec![18, 17, 16, 15, 14]);
    assert_eq!(neighbor_indices(4, 1, 5), vec![2, 0, 3]);
    assert!(neighbor_indices(1, 0, 5).is_empty());
    assert!(neighbor_indices(0, 0, 5).is_empty());
}

#[test]
fn diff_cache_ttl_expiration_sliding_refresh_and_cleanup() {
    let mut cache = DiffPrefetchCache::with_limits(Duration::from_secs(60), 16);
    let t0 = Instant::now();
    let k_wt = wt_key(1, "src/a.rs");
    let k_cm = commit_key("abc123", "src/a.rs", DiffOptions::default());

    cache.insert_working_tree(
        k_wt.clone(),
        DiffScope::WorkingTreeVsIndex,
        sample_diff("src/a.rs"),
        Some("LF"),
        t0,
    );
    cache.insert_commit(k_cm.clone(), sample_diff("src/a.rs"), Rc::new(OverviewRulerModel::default()), t0);
    assert_eq!(cache.working_tree_len(), 1);
    assert_eq!(cache.commit_len(), 1);

    let t30 = t0 + Duration::from_secs(30);
    assert!(cache.get_working_tree(&k_wt, t30).is_some());
    assert!(cache.has_fresh_commit(&k_cm, t30));

    let t65 = t0 + Duration::from_secs(65);
    assert!(cache.get_working_tree(&k_wt, t65).is_some());
    assert!(cache.get_commit(&k_cm, t65).is_none());
    assert_eq!(cache.commit_len(), 0);

    let t130 = t0 + Duration::from_secs(130);
    assert_eq!(cache.prune_expired(t130), 1);
    assert_eq!(cache.working_tree_len(), 0);
}

#[test]
fn diff_cache_invalidation_and_capacity_eviction() {
    let mut cache = DiffPrefetchCache::with_limits(Duration::from_secs(60), 3);
    let t0 = Instant::now();
    for i in 0..5usize {
        let path = format!("src/f{i}.rs");
        let ts = t0 + Duration::from_millis(i as u64);
        cache.insert_working_tree(wt_key(1, &path), DiffScope::WorkingTreeVsIndex, sample_diff(&path), None, ts);
    }
    assert_eq!(cache.working_tree_len(), 3);
    assert!(!cache.has_fresh_working_tree(&wt_key(1, "src/f0.rs"), t0 + Duration::from_secs(1)));
    assert!(cache.has_fresh_working_tree(&wt_key(1, "src/f4.rs"), t0 + Duration::from_secs(1)));
    assert!(!cache.has_fresh_working_tree(&wt_key(2, "src/f4.rs"), t0 + Duration::from_secs(1)));

    let opts_ws = DiffOptions { ignore_whitespace: true, ..Default::default() };
    let cm_a = commit_key("deadbeef", "src/f4.rs", DiffOptions::default());
    let cm_b = commit_key("deadbeef", "src/f4.rs", opts_ws);
    cache.insert_commit(cm_a.clone(), sample_diff("src/f4.rs"), Rc::new(OverviewRulerModel::default()), t0);
    assert!(cache.has_fresh_commit(&cm_a, t0));
    assert!(!cache.has_fresh_commit(&cm_b, t0));

    cache.clear_working_tree();
    assert_eq!(cache.working_tree_len(), 0);
    assert_eq!(cache.commit_len(), 1);

    cache.clear_all();
    assert_eq!(cache.commit_len(), 0);
}

#[test]
fn move_preview_keeps_patch_text_and_respects_toggle() {
    let raw = "diff --git a/sample b/sample\n--- a/sample\n+++ b/sample\n@@ -1,3 +1,3 @@\n-moved text\n first\n second\n+moved text\n";
    let diffs = Rc::new(crate::git::parse_unified_diff(raw, true));
    let mut cache = MovePreview::default();
    let display = cache.get(&diffs, true).unwrap();
    assert_eq!(display.hunks[0].lines[0].content, "→3 moved text");
    assert_eq!(display.hunks[0].lines[3].content, "←1 moved text");
    assert_eq!(diffs[0].hunks[0].lines[0].content, "moved text");
    assert!(cache.get(&diffs, false).is_none());
    assert!(cache.get(&sample_diff("other"), true).is_none());
}
