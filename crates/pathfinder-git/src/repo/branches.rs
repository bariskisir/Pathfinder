use crate::error::{GitError, GitResult};
use crate::repo::{BranchInfo, GitRepository};
use crate::runner::GitCommandSpec;

impl GitRepository {
    pub fn list_branches(&self) -> GitResult<Vec<BranchInfo>> {
        let fmt = "%(refname)\x1f%(refname:short)\x1f%(HEAD)\x1f%(upstream:short)\x1f%(upstream:track)\x1f%(objectname:short)\x1f%(subject)\x1e";
        let out = self.runner.run(
            &GitCommandSpec::new(
                &self.root,
                [
                    "--no-optional-locks",
                    "for-each-ref",
                    "--sort=-committerdate",
                    &format!("--format={fmt}"),
                    "refs/heads",
                    "refs/remotes",
                ],
            )
            .silent(),
        )?;
        let raw = out.stdout_lossy();
        let mut branches = Vec::new();
        for rec in raw.split('\x1e') {
            let trimmed = rec.trim_matches(|c| c == '\n' || c == '\r');
            if trimmed.is_empty() {
                continue;
            }
            let fields: Vec<&str> = trimmed.split('\x1f').collect();
            if fields.len() < 7 {
                continue;
            }
            let full_ref = fields[0].to_string();
            let name = fields[1].to_string();
            if full_ref.ends_with("/HEAD") {
                continue;
            }
            let is_remote = full_ref.starts_with("refs/remotes/");
            let is_current = fields[2].trim() == "*";
            let upstream = (!fields[3].is_empty()).then(|| fields[3].to_string());
            let (ahead, behind) = parse_track_counts(fields[4]);
            branches.push(BranchInfo {
                name,
                full_ref,
                is_remote,
                is_current,
                upstream,
                ahead,
                behind,
                commit_hash: fields[5].to_string(),
                commit_subject: fields[6].to_string(),
            });
        }
        Ok(branches)
    }

    pub fn create_branch(
        &self,
        name: &str,
        start_point: Option<&str>,
        checkout: bool,
    ) -> GitResult<()> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err(GitError::InvalidInput("branch name cannot be empty".into()));
        }
        let mut args = if checkout {
            vec![
                "checkout".to_string(),
                "-b".to_string(),
                trimmed.to_string(),
            ]
        } else {
            vec!["branch".to_string(), trimmed.to_string()]
        };
        if let Some(sp) = start_point
            && !sp.trim().is_empty()
        {
            args.push(sp.trim().to_string());
        }
        self.runner.run(&GitCommandSpec::new(&self.root, args))?;
        Ok(())
    }

    pub fn checkout(&self, target: &str) -> GitResult<()> {
        self.runner
            .run(&GitCommandSpec::new(&self.root, ["checkout", target, "--"]))?;
        Ok(())
    }

    pub fn checkout_remote_branch(&self, remote_branch: &str, local_name: &str) -> GitResult<()> {
        self.runner.run(&GitCommandSpec::new(
            &self.root,
            ["checkout", "-b", local_name, "--track", remote_branch],
        ))?;
        Ok(())
    }

    pub fn rename_branch(&self, old_name: &str, new_name: &str) -> GitResult<()> {
        self.runner.run(&GitCommandSpec::new(
            &self.root,
            ["branch", "-m", old_name, new_name],
        ))?;
        Ok(())
    }

    pub fn delete_branch(&self, name: &str, force: bool) -> GitResult<()> {
        let flag = if force { "-D" } else { "-d" };
        self.runner
            .run(&GitCommandSpec::new(&self.root, ["branch", flag, name]))?;
        Ok(())
    }

    pub fn delete_remote_branch(&self, remote: &str, branch: &str) -> GitResult<()> {
        self.runner.run(&GitCommandSpec::new(
            &self.root,
            ["push", remote, "--delete", branch],
        ))?;
        Ok(())
    }

    pub fn delete_remote_tracking_ref(&self, remote_branch: &str) -> GitResult<()> {
        self.runner.run(&GitCommandSpec::new(
            &self.root,
            ["branch", "-d", "-r", remote_branch],
        ))?;
        Ok(())
    }

    pub fn set_upstream(&self, branch: &str, upstream: &str) -> GitResult<()> {
        self.runner.run(&GitCommandSpec::new(
            &self.root,
            ["branch", "--set-upstream-to", upstream, branch],
        ))?;
        Ok(())
    }

    pub fn unset_upstream(&self, branch: &str) -> GitResult<()> {
        self.runner.run(&GitCommandSpec::new(
            &self.root,
            ["branch", "--unset-upstream", branch],
        ))?;
        Ok(())
    }
}

fn parse_track_counts(track: &str) -> (usize, usize) {
    let mut ahead = 0;
    let mut behind = 0;
    let inner = track.trim().trim_start_matches('[').trim_end_matches(']');
    for part in inner.split(',') {
        let p = part.trim();
        if let Some(n) = p.strip_prefix("ahead ") {
            ahead = n.trim().parse().unwrap_or(0);
        } else if let Some(n) = p.strip_prefix("behind ") {
            behind = n.trim().parse().unwrap_or(0);
        }
    }
    (ahead, behind)
}
