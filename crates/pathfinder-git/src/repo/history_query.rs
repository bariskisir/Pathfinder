use crate::error::GitResult;
use crate::repo::{GitRepository, LogQuery, ReflogEntry};
use crate::runner::GitCommandSpec;
use std::collections::HashSet;

impl GitRepository {
    /// Commit count for the given log query via `git rev-list --count`,
    /// allowing incremental virtualized graph views to show `loaded / total`.
    pub fn log_total_count(&self, query: &LogQuery) -> GitResult<usize> {
        // Pickaxe (`-S`) is expensive for a full rev-list scan; skip total counting in that case.
        if query
            .pickaxe_content
            .as_deref()
            .is_some_and(|s| !s.trim().is_empty())
        {
            return Ok(0);
        }
        let mut args = vec!["rev-list".to_string(), "--count".to_string()];
        if query.first_parent {
            args.push("--first-parent".to_string());
        }
        if query.all_refs {
            args.push("--all".to_string());
        } else if let Some(r) = &query.branch_or_ref
            && !r.trim().is_empty()
        {
            args.push(r.trim().to_string());
        } else {
            args.push("HEAD".to_string());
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
            return Ok(0);
        }
        Ok(out.stdout_lossy().trim().parse::<usize>().unwrap_or(0))
    }

    pub fn reflog(&self, max_count: usize) -> GitResult<Vec<ReflogEntry>> {
        let fmt = "%gd\x1f%H\x1f%h\x1f%gs\x1f%ci\x1e";
        let out = self.runner.run_raw(
            &GitCommandSpec::new(
                &self.root,
                [
                    "reflog",
                    &format!("-n{}", max_count.max(1)),
                    &format!("--format={fmt}"),
                ],
            )
            .silent(),
        )?;
        if !out.success {
            return Ok(Vec::new());
        }
        let mut entries = Vec::new();
        for rec in out.stdout_lossy().split('\x1e') {
            let trimmed = rec.trim_matches(|c| c == '\n' || c == '\r');
            if trimmed.is_empty() {
                continue;
            }
            let f: Vec<&str> = trimmed.split('\x1f').collect();
            if f.len() < 5 {
                continue;
            }
            let (action, message) = f[3]
                .split_once(':')
                .map(|(a, m)| (a.trim().to_string(), m.trim().to_string()))
                .unwrap_or_else(|| (f[3].to_string(), String::new()));
            entries.push(ReflogEntry {
                selector: f[0].to_string(),
                hash: f[1].to_string(),
                short_hash: f[2].to_string(),
                action,
                message,
                date: f[4].to_string(),
            });
        }
        Ok(entries)
    }

    /// Returns the set of commit hashes on local branches / `HEAD` that are not reachable
    /// from any remote tracking ref (`refs/remotes/*`), bounded to keep large repos instant.
    pub fn unpushed_commit_hashes(&self) -> HashSet<String> {
        let out = self.runner.run_raw(
            &GitCommandSpec::new(
                &self.root,
                [
                    "--no-optional-locks",
                    "rev-list",
                    "--max-count=5000",
                    "HEAD",
                    "--branches",
                    "--not",
                    "--remotes",
                ],
            )
            .silent(),
        );
        match out {
            Ok(res) if res.success => res
                .stdout_lossy()
                .lines()
                .map(str::trim)
                .filter(|l| !l.is_empty())
                .map(ToString::to_string)
                .collect(),
            _ => HashSet::new(),
        }
    }
}
