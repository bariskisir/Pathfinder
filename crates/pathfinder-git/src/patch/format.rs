use crate::diff::{DiffHunk, DiffLineKind, FileDiff};

pub(super) fn build_file_header(file_diff: &FileDiff) -> String {
    let old_p = if file_diff.is_new_file {
        "/dev/null".to_string()
    } else {
        format!("a/{}", file_diff.old_path)
    };
    let new_p = if file_diff.is_deleted_file {
        "/dev/null".to_string()
    } else {
        format!("b/{}", file_diff.new_path)
    };
    let mut header = format!(
        "diff --git a/{} b/{}\n",
        if file_diff.is_new_file {
            &file_diff.new_path
        } else {
            &file_diff.old_path
        },
        if file_diff.is_deleted_file {
            &file_diff.old_path
        } else {
            &file_diff.new_path
        }
    );
    if file_diff.is_new_file {
        header.push_str(&format!(
            "new file mode {}\n",
            file_diff.new_mode.as_deref().unwrap_or("100644")
        ));
    } else if file_diff.is_deleted_file {
        header.push_str(&format!(
            "deleted file mode {}\n",
            file_diff.old_mode.as_deref().unwrap_or("100644")
        ));
    }
    header.push_str(&format!("--- {old_p}\n+++ {new_p}\n"));
    header
}

pub(super) fn append_hunk_raw(out: &mut String, hunk: &DiffHunk) {
    out.push_str(&format!(
        "@@ -{},{} +{},{} @@\n",
        hunk.old_start, hunk.old_lines, hunk.new_start, hunk.new_lines
    ));
    for line in &hunk.lines {
        match line.kind {
            DiffLineKind::Context => {
                out.push(' ');
                out.push_str(&line.content);
                out.push('\n');
            }
            DiffLineKind::Addition => {
                out.push('+');
                out.push_str(&line.content);
                out.push('\n');
            }
            DiffLineKind::Deletion => {
                out.push('-');
                out.push_str(&line.content);
                out.push('\n');
            }
            DiffLineKind::NoNewline => {
                out.push_str(&line.content);
                out.push('\n');
            }
        }
    }
}
