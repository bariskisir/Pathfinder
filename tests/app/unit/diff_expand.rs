use super::*;
use crate::git::{PartialPatchAction, build_lines_patch, parse_unified_diff};

#[test]
fn count_and_parse_file_lines_handle_lf_crlf_and_eof() {
    assert_eq!(count_file_lines(b""), 0);
    assert_eq!(count_file_lines(b"one"), 1);
    assert_eq!(count_file_lines(b"one\n"), 1);
    assert_eq!(count_file_lines(b"one\r\ntwo\r\n"), 2);
    assert_eq!(count_file_lines(b"one\ntwo"), 2);

    let parsed = parse_file_lines_for_context(b"alpha\r\nbeta\ngamma");
    assert_eq!(
        parsed,
        vec![("alpha".to_string(), true), ("beta".to_string(), false), ("gamma".to_string(), false)]
    );
}

#[test]
fn expand_file_diff_gap_expands_only_requested_region_and_keeps_patches_valid() {
    let mut new_lines = Vec::new();
    for i in 1..=30u32 {
        let text = match i {
            6 => "line_06_changed".to_string(),
            17 => "line_17_changed".to_string(),
            _ => format!("line_{i:02}"),
        };
        new_lines.push((text, false));
    }

    let raw = "\
diff --git a/demo.rs b/demo.rs
--- a/demo.rs
+++ b/demo.rs
@@ -3,7 +3,7 @@
 line_03
 line_04
 line_05
-line_06
+line_06_changed
 line_07
 line_08
 line_09
@@ -14,7 +14,7 @@
 line_14
 line_15
 line_16
-line_17
+line_17_changed
 line_18
 line_19
 line_20
";
    let mut diffs = parse_unified_diff(raw, true);
    let fd = &mut diffs[0];
    fd.new_file_lines = Some(30);

    assert_eq!(fd.hidden_lines_before_hunk(0), 2);
    assert_eq!(fd.hidden_lines_before_hunk(1), 4);
    assert_eq!(fd.hidden_lines_after_last_hunk(), 10);

    assert!(expand_file_diff_gap(fd, 1, &new_lines));
    assert_eq!(fd.hunks.len(), 1);
    assert_eq!(fd.hidden_lines_before_hunk(0), 2);
    assert_eq!(fd.hidden_lines_after_last_hunk(), 10);
    assert_eq!(fd.hunks[0].old_start, 3);
    assert_eq!(fd.hunks[0].old_lines, 18);
    assert_eq!(fd.hunks[0].new_start, 3);
    assert_eq!(fd.hunks[0].new_lines, 18);
    assert!(fd.hunks[0].lines.iter().any(|l| l.content == "line_11" && l.new_lineno == Some(11)));

    let changed_idx = fd.hunks[0].lines.iter().position(|l| l.content == "line_17_changed").unwrap();
    let patch = build_lines_patch(fd, 0, &[changed_idx], PartialPatchAction::Stage).unwrap();
    assert!(patch.contains("+line_17_changed"));
    assert!(patch.contains(" line_11"));

    assert!(expand_file_diff_gap(fd, 0, &new_lines));
    assert_eq!(fd.hidden_lines_before_hunk(0), 0);
    assert_eq!(fd.hidden_lines_after_last_hunk(), 10);
    assert_eq!(fd.hunks[0].new_start, 1);

    assert!(expand_file_diff_gap(fd, 1, &new_lines));
    assert_eq!(fd.hidden_lines_after_last_hunk(), 0);
    assert_eq!(fd.hunks[0].new_lines, 30);
    assert_eq!(fd.hunks[0].lines.last().unwrap().content, "line_30");
}
