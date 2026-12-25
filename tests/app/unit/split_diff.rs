use super::model::{build_split_diff_doc, count_split_blocks};
use super::scroll_sync::interp_hunk_scroll;
use crate::git::parse_unified_diff;
use crate::state::DIFF_LINE_HEIGHT;
use crate::ui::views::diff_gutter::SplitBlockKind;
use crate::ui::views::wrap::{count_wrapped_lines, estimate_split_cols, wrapped_text_height};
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

    assert_eq!(hunk.left_lines.len(), 8);

    assert_eq!(hunk.right_lines.len(), 11);

    assert_eq!(hunk.blocks.len(), 3);
    assert_eq!(hunk.blocks[0].action.kind, SplitBlockKind::PureAddition);
    assert_eq!(hunk.blocks[0].left_y0, hunk.blocks[0].left_y1);
    assert_eq!(hunk.blocks[0].right_y1 - hunk.blocks[0].right_y0, DIFF_LINE_HEIGHT);
    assert_eq!(hunk.left_lines[0].seam_bottom, Some((0, SplitBlockKind::PureAddition)));

    assert_eq!(hunk.blocks[1].action.kind, SplitBlockKind::Modified);
    assert_eq!(hunk.blocks[1].left_y1 - hunk.blocks[1].left_y0, DIFF_LINE_HEIGHT);
    assert_eq!(hunk.blocks[1].right_y1 - hunk.blocks[1].right_y0, DIFF_LINE_HEIGHT);

    assert_eq!(hunk.blocks[2].action.kind, SplitBlockKind::PureAddition);
    assert_eq!(hunk.blocks[2].left_y0, hunk.blocks[2].left_y1);
    assert_eq!(hunk.blocks[2].right_y1 - hunk.blocks[2].right_y0, DIFF_LINE_HEIGHT * 2.0);
    assert_eq!(hunk.left_lines[6].seam_bottom, Some((2, SplitBlockKind::PureAddition)));
    assert_eq!(hunk.body_height, hunk.right_total_h);
}

#[test]
fn word_wrap_heights_fit_tightly_without_extra_whitespace() {
    let single = "            FocusedPane::Journal => self.move_selection_journal(delta, cx),";
    let wrapped = "            FocusedPane::WorkflowGraph => self.move_selection_workflow_graph(delta, cx),";
    assert_eq!(count_wrapped_lines(single, 76), 1);
    assert_eq!(wrapped_text_height(single, 76, true), DIFF_LINE_HEIGHT);
    assert_eq!(count_wrapped_lines(wrapped, 76), 2);
    assert_eq!(wrapped_text_height(wrapped, 76, true), 29.0);
    assert_eq!(wrapped_text_height(wrapped, 76, false), DIFF_LINE_HEIGHT);
    assert!(estimate_split_cols(1200.0, true, 38.0, 48.0) >= 70);
}

#[test]
fn piecewise_scroll_sync_aligns_top_middle_and_bottom() {
    let mut raw = String::from("diff --git a/a.rs b/a.rs\n--- a/a.rs\n+++ b/a.rs\n@@ -1,60 +1,80 @@\n");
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

#[test]
fn connector_x_stops_stay_flat_behind_gutter_buttons_before_curving() {
    use super::bezier::compute_connector_x_stops;
    use crate::ui::views::diff_gutter::DIFF_GUTTER_WIDTH;

    let (xl, xr) = compute_connector_x_stops(100.0, DIFF_GUTTER_WIDTH, 5.0, 32.0);
    assert!((xl - 105.0).abs() < 0.01);
    assert!((xr - (100.0 + DIFF_GUTTER_WIDTH - 32.0)).abs() < 0.01);
    assert!(xr - xl >= 8.0);

    let (xl2, xr2) = compute_connector_x_stops(100.0, DIFF_GUTTER_WIDTH, 32.0, 5.0);
    assert!((xl2 - 132.0).abs() < 0.01);
    assert!((xr2 - (100.0 + DIFF_GUTTER_WIDTH - 5.0)).abs() < 0.01);

    let (xl3, xr3) = compute_connector_x_stops(100.0, DIFF_GUTTER_WIDTH, 18.0, 18.0);
    assert!((xl3 - 118.0).abs() < 0.01);
    assert!((xr3 - (100.0 + DIFF_GUTTER_WIDTH - 18.0)).abs() < 0.01);

    let (xl4, xr4) = compute_connector_x_stops(10.0, 20.0, 32.0, 32.0);
    assert!(xr4 - xl4 >= 7.99);
    assert!(xl4 > 10.0 && xr4 < 30.0);
}
