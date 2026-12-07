use crate::error::GitResult;
use crate::repo::{BlameLine, GitRepository};
use crate::runner::GitCommandSpec;

impl GitRepository {
    pub fn blame(&self, rel_path: &str, revision: Option<&str>) -> GitResult<Vec<BlameLine>> {
        let mut args = vec!["blame".to_string(), "--porcelain".to_string()];
        if let Some(rev) = revision
            && !rev.trim().is_empty()
        {
            args.push(rev.trim().to_string());
        }
        args.push("--".to_string());
        args.push(rel_path.to_string());

        let out = self
            .runner
            .run(&GitCommandSpec::new(&self.root, args).silent())?;
        Ok(parse_blame_porcelain(&out.stdout_lossy()))
    }
}

fn parse_blame_porcelain(raw: &str) -> Vec<BlameLine> {
    #[derive(Clone, Default)]
    struct CommitMeta {
        author: String,
        author_time: i64,
        summary: String,
        previous: Option<String>,
    }

    let mut cache: std::collections::HashMap<String, CommitMeta> = std::collections::HashMap::new();
    let mut lines_out = Vec::new();
    let mut current_hash = String::new();
    let mut current_lineno: u32 = 0;

    for raw_line in raw.lines() {
        let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
        if let Some(code) = line.strip_prefix('\t') {
            let meta = cache.get(&current_hash).cloned().unwrap_or_default();
            let short_hash = pathfinder_core::truncate_chars(&current_hash, 7).to_string();
            lines_out.push(BlameLine {
                lineno: current_lineno,
                commit_hash: current_hash.clone(),
                short_hash,
                author: meta.author,
                author_time: meta.author_time,
                summary: meta.summary,
                content: code.to_string(),
                previous_commit: meta.previous,
            });
            continue;
        }

        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 3
            && parts[0].len() == 40
            && parts[0].chars().all(|c| c.is_ascii_hexdigit())
        {
            current_hash = parts[0].to_string();
            current_lineno = parts[2].parse().unwrap_or(0);
            cache.entry(current_hash.clone()).or_default();
            continue;
        }

        if let Some(meta) = cache.get_mut(&current_hash) {
            if let Some(v) = line.strip_prefix("author ") {
                meta.author = v.to_string();
            } else if let Some(v) = line.strip_prefix("author-time ") {
                meta.author_time = v.parse().unwrap_or(0);
            } else if let Some(v) = line.strip_prefix("summary ") {
                meta.summary = v.to_string();
            } else if let Some(v) = line.strip_prefix("previous ")
                && let Some(prev_hash) = v.split_whitespace().next()
            {
                meta.previous = Some(prev_hash.to_string());
            }
        }
    }

    lines_out
}
