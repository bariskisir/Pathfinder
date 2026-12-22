use super::model::{build_split_diff_doc, count_split_blocks};
use super::scroll_sync::interp_hunk_scroll;
use crate::state::DIFF_LINE_HEIGHT;
use crate::ui::views::diff_gutter::SplitBlockKind;
use crate::ui::views::wrap::{count_wrapped_lines, estimate_split_cols, wrapped_text_height};
use pathfinder_git::parse_unified_diff;
use std::collections::HashSet;

#[test]
fn zero_gap_split_doc_omits_blank_rows_and_emits_bezier_blocks() {
    let raw = "\
diff --git a/src/keyboard_nav.rs b/src/keyboard_nav.rs
index 1111111..2222222 100644
--- a/src/keyboard_nav.rs
+++ b/src/keyboard_nav.rs
@@ -32,14 +32,17 @@
     {
+        self.move_selection_special_view(delta, cx);
         return;
     }
     match self.focused_pane {
         FocusedPane::Journal => self.move_selection_journal(delta, cx),
         FocusedPane::Repositories => self.move_selection_repositories(delta, cx),
-        FocusedPane::Changes => {}
+        FocusedPane::Changes => self.scroll_active_diff(delta, cx),
+        FocusedPane::CommitFiles => self.move_selection_commit_files(delta, cx),
+        FocusedPane::CommitDiff => self.scroll_commit_diff(delta, cx),
     }
";
    let diffs = parse_unified_diff(raw, true);
    let fd = &diffs[0];
    assert_eq!(count_split_blocks(fd), 3);

    let doc = build_split_diff_doc(fd, 84, true, true, &HashSet::new(), None);
    assert_eq!(doc.hunks.len(), 1);
    let hunk = &doc.hunks[0];

    // Left has ONLY real Context + Deletion lines (7 context + 1 deletion = 8), ZERO blank rows!
    assert_eq!(hunk.left_lines.len(), 8);
    // Right has ONLY real Context + Addition lines (7 context + 4 additions = 11), ZERO blank rows!
    assert_eq!(hunk.right_lines.len(), 11);
    // Exact 3 connector blocks: PureAddition, Modified, PureAddition.
    assert_eq!(hunk.blocks.len(), 3);
    assert_eq!(hunk.blocks[0].action.kind, SplitBlockKind::PureAddition);
    assert_eq!(hunk.blocks[0].left_y0, hunk.blocks[0].left_y1);
    assert_eq!(
        hunk.blocks[0].right_y1 - hunk.blocks[0].right_y0,
        DIFF_LINE_HEIGHT
    );
    assert_eq!(
        hunk.left_lines[0].seam_bottom,
        Some((0, SplitBlockKind::PureAddition))
    );

    assert_eq!(hunk.blocks[1].action.kind, SplitBlockKind::Modified);
    assert_eq!(
        hunk.blocks[1].left_y1 - hunk.blocks[1].left_y0,
        DIFF_LINE_HEIGHT
    );
    assert_eq!(
        hunk.blocks[1].right_y1 - hunk.blocks[1].right_y0,
        DIFF_LINE_HEIGHT
    );

    assert_eq!(hunk.blocks[2].action.kind, SplitBlockKind::PureAddition);
    assert_eq!(hunk.blocks[2].left_y0, hunk.blocks[2].left_y1);
    assert_eq!(
        hunk.blocks[2].right_y1 - hunk.blocks[2].right_y0,
        DIFF_LINE_HEIGHT * 2.0
    );
    assert_eq!(
        hunk.left_lines[6].seam_bottom,
        Some((2, SplitBlockKind::PureAddition))
    );
    assert_eq!(hunk.body_height, hunk.right_total_h);
}

#[test]
fn word_wrap_heights_fit_tightly_without_extra_whitespace() {
    let single = "            FocusedPane::Journal => self.move_selection_journal(delta, cx),";
    let wrapped =
        "            FocusedPane::WorkflowGraph => self.move_selection_workflow_graph(delta, cx),";
    assert_eq!(count_wrapped_lines(single, 76), 1);
    assert_eq!(wrapped_text_height(single, 76, true), DIFF_LINE_HEIGHT);
    assert_eq!(count_wrapped_lines(wrapped, 76), 2);
    assert_eq!(wrapped_text_height(wrapped, 76, true), 37.0);
    assert_eq!(wrapped_text_height(wrapped, 76, false), DIFF_LINE_HEIGHT);
    assert!(estimate_split_cols(1200.0, true, 38.0, 48.0) >= 70);
}

#[test]
fn piecewise_scroll_sync_aligns_top_middle_and_bottom() {
    let mut raw =
        String::from("diff --git a/a.rs b/a.rs\n--- a/a.rs\n+++ b/a.rs\n@@ -1,60 +1,80 @@\n");
    for i in 1..=10 {
        raw.push_str(&format!(" let a{i} = {i};\n"));
    }
    for i in 1..=20 {
        raw.push_str(&format!("+let added_{i} = {i};\n"));
    }
    for i in 11..=60 {
        raw.push_str(&format!(" let a{i} = {i};\n"));
    }
    let diffs = parse_unified_diff(&raw, false);
    let doc = build_split_diff_doc(&diffs[0], 80, false, false, &HashSet::new(), None);
    let hunk = &doc.hunks[0];
    let vh = 300.0;
    assert_eq!(interp_hunk_scroll(hunk, 0.0, vh), (0.0, 0.0));
    let max_s = (hunk.body_height - vh).max(0.0);
    let (l_end, r_end) = interp_hunk_scroll(hunk, max_s, vh);
    assert!((l_end - (hunk.left_total_h - vh)).abs() < 1.0);
    assert!((r_end - (hunk.right_total_h - vh)).abs() < 1.0);
}
