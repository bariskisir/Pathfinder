use crate::error::{GitError, GitResult};
use crate::graph::{CommitEntry, GraphRow, compute_commit_graph, parse_ref_decorations};
use crate::repo::{GitRepository, LogQuery};
use crate::runner::GitCommandSpec;

impl GitRepository {
    pub fn log(&self, query: &LogQuery) -> GitResult<Vec<CommitEntry>> {
        let max_count = if query.max_count == 0 {
            300
        } else {
            query.max_count
        };
        let fmt = "%H\x1f%h\x1f%P\x1f%an\x1f%ae\x1f%at\x1f%s\x1f%b\x1f%D\x1e";
        let order_flag = if query.date_order {
            "--date-order"
        } else {
            "--topo-order"
        };
        let mut args = vec![
            "--no-optional-locks".to_string(),
            "log".to_string(),
            "--decorate=full".to_string(),
            order_flag.to_string(),
            format!("-n{max_count}"),
            format!("--format={fmt}"),
        ];
        if query.skip > 0 {
            args.push(format!("--skip={}", query.skip));
        }
        if query.first_parent {
            args.push("--first-parent".to_string());
        }
        if query.all_refs {
            args.push("--all".to_string());
        } else if !query.extra_refs.is_empty() {
            args.extend(query.extra_refs.iter().map(|r| r.trim().to_string()));
        } else if let Some(r) = &query.branch_or_ref
            && !r.trim().is_empty()
        {
            args.push(r.trim().to_string());
        }
        if let Some(msg) = &query.search_message
            && !msg.trim().is_empty()
        {
            args.push("--regexp-ignore-case".to_string());
            args.push(format!("--grep={}", msg.trim()));
        }
        if let Some(author) = &query.search_author
            && !author.trim().is_empty()
        {
            args.push("--regexp-ignore-case".to_string());
            args.push(format!("--author={}", author.trim()));
        }
        if let Some(pickaxe) = &query.pickaxe_content
            && !pickaxe.trim().is_empty()
        {
            args.push(format!("-S{}", pickaxe.trim()));
        }
        if let Some(since) = &query.since
            && !since.trim().is_empty()
        {
            args.push(format!("--since={}", since.trim()));
        }
        if let Some(until) = &query.until
            && !until.trim().is_empty()
        {
            args.push(format!("--until={}", until.trim()));
        }
        if query.follow_renames && query.path_filter.is_some() {
            args.push("--follow".to_string());
        }
        if let Some(path) = &query.path_filter
            && !path.trim().is_empty()
        {
            args.push("--".to_string());
            args.push(path.trim().to_string());
        }

        let out = self
            .runner
            .run_raw(&GitCommandSpec::new(&self.root, args).silent())?;
        if !out.success {
            let err = out.stderr_lossy();
            if err.contains("does not have any commits yet")
                || err.contains("bad default revision 'HEAD'")
            {
                return Ok(Vec::new());
            }
            return Err(GitError::CommandFailed {
                command: "git log".to_string(),
                exit_code: out.exit_code,
                stderr: err,
            });
        }

        let raw = out.stdout_lossy();
        let mut commits = Vec::new();
        for rec in raw.split('\x1e') {
            let trimmed = rec.trim_matches(|c| c == '\n' || c == '\r');
            if trimmed.is_empty() {
                continue;
            }
            let f: Vec<&str> = trimmed.split('\x1f').collect();
            if f.len() < 9 {
                continue;
            }
            let parents: Vec<String> = f[2]
                .split_whitespace()
                .filter(|s| !s.is_empty())
                .map(ToString::to_string)
                .collect();
            commits.push(CommitEntry {
                hash: f[0].to_string(),
                short_hash: f[1].to_string(),
                parents,
                author_name: f[3].to_string(),
                author_email: f[4].to_string(),
                author_timestamp: f[5].parse().unwrap_or(0),
                subject: f[6].to_string(),
                body: f[7].trim().to_string(),
                refs: parse_ref_decorations(f[8]),
                unpushed: false,
            });
        }
        Ok(commits)
    }

    pub fn log_graph(&self, query: &LogQuery) -> GitResult<Vec<GraphRow>> {
        let commits = self.log(query)?;
        Ok(compute_commit_graph(commits))
    }

    /// Fetches a single fixed-size page of commits (`page_size`, e.g. 100) in O(page_size + 1)
    /// time without ever invoking an expensive full-history `git rev-list --count --all` scan.
    /// Returns `(commits_for_page, has_next_page)`.
    pub fn log_page(
        &self,
        query: &LogQuery,
        page_size: usize,
    ) -> GitResult<(Vec<CommitEntry>, bool)> {
        let size = page_size.max(1);
        let mut q = query.clone();
        q.max_count = size.saturating_add(1);
        let mut commits = self.log(&q)?;
        let has_more = commits.len() > size;
        if has_more {
            commits.truncate(size);
        }
        if !commits.is_empty() {
            let unpushed = self.unpushed_commit_hashes();
            if !unpushed.is_empty() {
                for c in &mut commits {
                    c.unpushed = unpushed.contains(&c.hash);
                }
            }
        }
        Ok((commits, has_more))
    }

    pub fn journal(&self, max_count: usize) -> GitResult<Vec<GraphRow>> {
        self.log_graph(&LogQuery {
            max_count,
            all_refs: false,
            ..Default::default()
        })
    }

    /// Fetches a single paginated slice of current-branch commits for the Journal pane.
    /// Returns `(rows_for_page, has_more)` in O(page_size + 1) time.
    pub fn journal_page(&self, skip: usize, page_size: usize) -> GitResult<(Vec<GraphRow>, bool)> {
        let query = LogQuery {
            skip,
            all_refs: false,
            ..Default::default()
        };
        let (commits, has_more) = self.log_page(&query, page_size)?;
        Ok((compute_commit_graph(commits), has_more))
    }

    /// Dedicated file history with `--follow` rename tracking.
    pub fn file_history(&self, rel_path: &str, max_count: usize) -> GitResult<Vec<CommitEntry>> {
        self.log(&LogQuery {
            max_count: max_count.max(1),
            all_refs: false,
            path_filter: Some(rel_path.to_string()),
            follow_renames: true,
            ..Default::default()
        })
    }
}
