use super::types::{DiffHunk, DiffLine, DiffLineKind, FileDiff, SplitDiffRow};

pub fn build_untracked_file_diff(rel_path: &str, content: &str) -> FileDiff {
    build_untracked_file_diff_limited(rel_path, content, 4_000)
}

pub fn build_untracked_file_diff_limited(rel_path: &str, content: &str, max_lines: usize) -> FileDiff {
    let mut lines = Vec::new();
    let mut total_lines = 0usize;
    let mut truncated = false;
    for (idx, text) in content.split_terminator('\n').enumerate() {
        total_lines += 1;
        if max_lines > 0 && lines.len() >= max_lines {
            truncated = true;
            continue;
        }
        let (clean, has_cr) = match text.strip_suffix('\r') {
            Some(stripped) => (stripped, true),
            None => (text, false),
        };
        lines.push(DiffLine {
            kind: DiffLineKind::Addition,
            old_lineno: None,
            new_lineno: Some((idx + 1) as u32),
            content: clean.to_string(),
            inline_spans: Vec::new(),
            has_cr,
        });
    }
    let kept = lines.len();
    let hunks = if kept == 0 {
        Vec::new()
    } else {
        vec![DiffHunk {
            old_start: 0,
            old_lines: 0,
            new_start: 1,
            new_lines: kept as u32,
            header: format!("@@ -0,0 +1,{kept} @@ (untracked file)"),
            lines,
        }]
    };
    FileDiff {
        old_path: "/dev/null".to_string(),
        new_path: rel_path.to_string(),
        is_binary: false,
        is_new_file: true,
        is_deleted_file: false,
        is_renamed: false,
        old_mode: None,
        new_mode: Some("100644".to_string()),
        hunks,
        additions: total_lines,
        deletions: 0,
        truncated,
        total_lines,
        new_file_lines: Some(total_lines.min(u32::MAX as usize) as u32),
    }
}

pub fn to_split_rows(file_diff: &FileDiff) -> impl Iterator<Item = SplitDiffRow<'_>> {
    file_diff.hunks.iter().enumerate().flat_map(|(hunk_index, hunk)| {
        let header = SplitDiffRow { hunk_index, hunk_header: Some(&hunk.header), left: None, right: None };
        let mut lines = hunk.lines.as_slice();
        let mut deleted = [].iter();
        let mut added = [].iter();
        let body = std::iter::from_fn(move || {
            loop {
                if deleted.len() > 0 || added.len() > 0 {
                    return Some(SplitDiffRow {
                        hunk_index,
                        hunk_header: None,
                        left: deleted.next(),
                        right: added.next(),
                    });
                }
                let (first, rest) = lines.split_first()?;
                match first.kind {
                    DiffLineKind::Context => {
                        lines = rest;
                        return Some(SplitDiffRow {
                            hunk_index,
                            hunk_header: None,
                            left: Some(first),
                            right: Some(first),
                        });
                    }
                    DiffLineKind::NoNewline => lines = rest,
                    DiffLineKind::Deletion | DiffLineKind::Addition => {
                        deleted = take_run(&mut lines, DiffLineKind::Deletion).iter();
                        added = take_run(&mut lines, DiffLineKind::Addition).iter();
                    }
                }
            }
        });
        std::iter::once(header).chain(body)
    })
}

fn take_run<'a>(lines: &mut &'a [DiffLine], kind: DiffLineKind) -> &'a [DiffLine] {
    let count = lines.iter().take_while(|line| line.kind == kind).count();
    let (run, rest) = lines.split_at(count);
    *lines = rest;
    run
}
