use pathfinder_git::BlameLine;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlameRowMeta {
    pub is_run_start: bool,
    pub short_hash: String,
    pub author: String,
    pub date: String,
    pub is_uncommitted: bool,
}

pub fn is_uncommitted_hash(hash: &str) -> bool {
    hash.is_empty() || hash.chars().all(|c| c == '0')
}

pub fn format_blame_date(author_time: i64) -> String {
    if author_time <= 0 {
        return String::new();
    }
    chrono::DateTime::from_timestamp(author_time, 0)
        .map(|dt| dt.format("%Y-%m-%d").to_string())
        .unwrap_or_default()
}

pub fn is_blame_run_start(lines: &[BlameLine], idx: usize) -> bool {
    idx == 0
        || lines.get(idx - 1).map(|l| l.commit_hash.as_str())
            != lines.get(idx).map(|l| l.commit_hash.as_str())
}

/// Computes display metadata for blame line `idx`: commit id, author, and date
/// are populated only on the first line of each consecutive same-commit run.
pub fn blame_row_meta(lines: &[BlameLine], idx: usize) -> BlameRowMeta {
    let Some(line) = lines.get(idx) else {
        return BlameRowMeta {
            is_run_start: false,
            short_hash: String::new(),
            author: String::new(),
            date: String::new(),
            is_uncommitted: true,
        };
    };
    let is_run_start = is_blame_run_start(lines, idx);
    let is_uncommitted = is_uncommitted_hash(&line.commit_hash);
    if is_run_start {
        BlameRowMeta {
            is_run_start: true,
            short_hash: line.short_hash.clone(),
            author: line.author.clone(),
            date: format_blame_date(line.author_time),
            is_uncommitted,
        }
    } else {
        BlameRowMeta {
            is_run_start: false,
            short_hash: String::new(),
            author: String::new(),
            date: String::new(),
            is_uncommitted,
        }
    }
}
