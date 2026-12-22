use crate::error::GitResult;
use crate::repo::{GitRepository, MergeMode, RebaseOptions, ResetMode};
use crate::runner::GitCommandSpec;

impl GitRepository {
    fn is_merge_commit(&self, rev: &str) -> bool {
        self.runner
            .run_raw(
                &GitCommandSpec::new(&self.root, ["rev-list", "--parents", "-n", "1", rev])
                    .silent(),
            )
            .ok()
            .filter(|o| o.success)
            .is_some_and(|o| o.stdout_lossy().split_whitespace().count() > 2)
    }

    pub fn merge(&self, branch: &str, mode: MergeMode, no_commit: bool) -> GitResult<()> {
        let mut args = vec!["merge".to_string()];
        match mode {
            MergeMode::Default => {}
            MergeMode::FastForwardOnly => args.push("--ff-only".to_string()),
            MergeMode::NoFastForward => args.push("--no-ff".to_string()),
            MergeMode::Squash => args.push("--squash".to_string()),
        }
        if no_commit && mode != MergeMode::Squash {
            args.push("--no-commit".to_string());
        }
        args.push("--".to_string());
        args.push(branch.to_string());
        self.runner.run(&GitCommandSpec::new(&self.root, args))?;
        Ok(())
    }

    pub fn merge_abort(&self) -> GitResult<()> {
        self.runner
            .run(&GitCommandSpec::new(&self.root, ["merge", "--abort"]))?;
        Ok(())
    }

    pub fn merge_continue(&self) -> GitResult<()> {
        self.runner.run(
            &GitCommandSpec::new(&self.root, ["merge", "--continue"])
                .with_env("GIT_EDITOR", "true"),
        )?;
        Ok(())
    }

    pub fn rebase(&self, onto: &str, autostash: bool) -> GitResult<()> {
        self.rebase_with_options(&RebaseOptions {
            onto: onto.to_string(),
            upstream: None,
            autostash,
            rebase_merges: false,
        })
    }

    pub fn rebase_with_options(&self, opts: &RebaseOptions) -> GitResult<()> {
        let mut args = vec!["rebase".to_string()];
        if opts.autostash {
            args.push("--autostash".to_string());
        }
        if opts.rebase_merges {
            args.push("--rebase-merges".to_string());
        }
        if let Some(upstream) = &opts.upstream
            && !upstream.trim().is_empty()
        {
            args.push("--onto".to_string());
            args.push(opts.onto.trim().to_string());
            args.push(upstream.trim().to_string());
        } else {
            args.push(opts.onto.trim().to_string());
        }
        self.runner.run(&GitCommandSpec::new(&self.root, args))?;
        Ok(())
    }

    pub fn rebase_continue(&self) -> GitResult<()> {
        self.runner.run(
            &GitCommandSpec::new(&self.root, ["rebase", "--continue"])
                .with_env("GIT_EDITOR", "true"),
        )?;
        Ok(())
    }

    pub fn rebase_skip(&self) -> GitResult<()> {
        self.runner
            .run(&GitCommandSpec::new(&self.root, ["rebase", "--skip"]))?;
        Ok(())
    }

    pub fn rebase_abort(&self) -> GitResult<()> {
        self.runner
            .run(&GitCommandSpec::new(&self.root, ["rebase", "--abort"]))?;
        Ok(())
    }

    pub fn cherry_pick(&self, commits: &[String], no_commit: bool) -> GitResult<()> {
        self.cherry_pick_with_options(commits, no_commit, false)
    }

    pub fn cherry_pick_with_options(
        &self,
        commits: &[String],
        no_commit: bool,
        append_sha: bool,
    ) -> GitResult<()> {
        if commits.is_empty() {
            return Ok(());
        }
        let mut args = vec!["cherry-pick".to_string()];
        if no_commit {
            args.push("--no-commit".to_string());
        }
        if append_sha && !no_commit {
            args.push("-x".to_string());
        }
        if commits.len() == 1 && self.is_merge_commit(&commits[0]) {
            args.push("-m".to_string());
            args.push("1".to_string());
        }
        args.extend(commits.iter().cloned());
        self.runner.run(&GitCommandSpec::new(&self.root, args))?;
        Ok(())
    }

    pub fn cherry_pick_abort(&self) -> GitResult<()> {
        self.runner
            .run(&GitCommandSpec::new(&self.root, ["cherry-pick", "--abort"]))?;
        Ok(())
    }

    pub fn cherry_pick_continue(&self) -> GitResult<()> {
        self.runner.run(
            &GitCommandSpec::new(&self.root, ["cherry-pick", "--continue"])
                .with_env("GIT_EDITOR", "true"),
        )?;
        Ok(())
    }

    pub fn revert_commit(&self, commit: &str, no_commit: bool) -> GitResult<()> {
        let mut args = vec!["revert".to_string()];
        if no_commit {
            args.push("--no-commit".to_string());
        } else {
            args.push("--no-edit".to_string());
        }
        if self.is_merge_commit(commit) {
            args.push("-m".to_string());
            args.push("1".to_string());
        }
        args.push(commit.to_string());
        self.runner.run(&GitCommandSpec::new(&self.root, args))?;
        Ok(())
    }

    pub fn revert_continue(&self) -> GitResult<()> {
        self.runner.run(
            &GitCommandSpec::new(&self.root, ["revert", "--continue"])
                .with_env("GIT_EDITOR", "true"),
        )?;
        Ok(())
    }

    pub fn revert_abort(&self) -> GitResult<()> {
        self.runner
            .run(&GitCommandSpec::new(&self.root, ["revert", "--abort"]))?;
        Ok(())
    }

    pub fn reset(&self, target: &str, mode: ResetMode) -> GitResult<()> {
        let flag = match mode {
            ResetMode::Soft => "--soft",
            ResetMode::Mixed => "--mixed",
            ResetMode::Hard => "--hard",
        };
        self.runner
            .run(&GitCommandSpec::new(&self.root, ["reset", flag, target]))?;
        Ok(())
    }

    /// Returns parent commit SHAs for `rev` in parent-index order (empty for root commits).
    pub fn commit_parent_hashes(&self, rev: &str) -> GitResult<Vec<String>> {
        let rev = rev.trim();
        if rev.is_empty() {
            return Err(crate::error::GitError::InvalidInput(
                "commit revision cannot be empty".to_string(),
            ));
        }
        let out = self.runner.run(
            &GitCommandSpec::new(
                &self.root,
                [
                    "--no-optional-locks",
                    "rev-list",
                    "--parents",
                    "-n",
                    "1",
                    rev,
                ],
            )
            .silent(),
        )?;
        Ok(out
            .stdout_lossy()
            .split_whitespace()
            .skip(1)
            .map(str::to_string)
            .collect())
    }

    /// Reverts a merge commit by selecting the 1-based `mainline` parent index (`git revert -m`).
    pub fn revert_commit_with_mainline(
        &self,
        commit: &str,
        mainline: u32,
        no_commit: bool,
    ) -> GitResult<()> {
        if mainline == 0 {
            return Err(crate::error::GitError::InvalidInput(
                "mainline parent index must be >= 1".to_string(),
            ));
        }
        let mut args = vec!["revert".to_string(), "-m".to_string(), mainline.to_string()];
        if no_commit {
            args.push("--no-commit".to_string());
        } else {
            args.push("--no-edit".to_string());
        }
        args.push("--".to_string());
        args.push(commit.trim().to_string());
        self.runner.run(&GitCommandSpec::new(&self.root, args))?;
        Ok(())
    }

    /// Checks out `branch` and rebases it onto current `HEAD` (`git rebase HEAD <branch>`).
    pub fn rebase_branch_onto_head(&self, branch: &str, autostash: bool) -> GitResult<()> {
        let branch = branch.trim();
        if branch.is_empty() {
            return Err(crate::error::GitError::InvalidInput(
                "branch name cannot be empty".to_string(),
            ));
        }
        let mut args = vec!["rebase".to_string()];
        if autostash {
            args.push("--autostash".to_string());
        }
        args.push("HEAD".to_string());
        args.push(branch.to_string());
        self.runner.run(&GitCommandSpec::new(&self.root, args))?;
        Ok(())
    }

    /// Resumes an active merge-backend rebase and pauses after the next queued commit.
    ///
    /// Returns `Ok(true)` when the rebase remains paused for further steps, or `Ok(false)`
    /// once the rebase finishes.
    pub fn rebase_step(&self) -> GitResult<bool> {
        let todo = self.git_dir.join("rebase-merge").join("git-rebase-todo");
        let original = std::fs::read(&todo).map_err(|error| {
            crate::error::GitError::InvalidInput(format!(
                "rebase step requires an active merge-backend rebase: {error}"
            ))
        })?;
        let commands: Vec<(usize, &[u8])> = original
            .split_inclusive(|byte| *byte == b'\n')
            .scan(0usize, |offset, line| {
                *offset += line.len();
                Some((*offset, line.trim_ascii_start()))
            })
            .filter(|(_, line)| !line.is_empty() && !line.starts_with(b"#"))
            .take(2)
            .collect();

        // Distinguish our temporary pause marker with trailing tab+space so failed
        // continues only remove the injected break line without clobbering user breaks.
        const PAUSE: &[u8] = b"break \t \t\n";
        if let [(end, first), ..] = commands.as_slice() {
            let command = first.split(u8::is_ascii_whitespace).next();
            match command {
                Some(b"pick" | b"p" | b"reword" | b"r") => {}
                Some(b"break" | b"b" | b"edit" | b"e") => {
                    self.rebase_continue()?;
                    return Ok(todo.try_exists().unwrap_or(false));
                }
                _ => {
                    return Err(crate::error::GitError::InvalidInput(
                        "next rebase instruction is not a single commit; use Continue".to_string(),
                    ));
                }
            }
            if commands.len() > 1 {
                if original.windows(PAUSE.len()).any(|w| w == PAUSE) {
                    return Err(crate::error::GitError::InvalidInput(
                        "a rebase step pause is already scheduled; use Continue".to_string(),
                    ));
                }
                let mut updated = original.clone();
                updated.splice(*end..*end, PAUSE.iter().copied());
                std::fs::write(&todo, &updated)?;
                if let Err(err) = self.rebase_continue() {
                    if let Ok(mut remaining) = std::fs::read(&todo)
                        && let Some(pos) = remaining
                            .split_inclusive(|byte| *byte == b'\n')
                            .scan(0usize, |offset, line| {
                                let start = *offset;
                                *offset += line.len();
                                Some((start, line))
                            })
                            .find_map(|(start, line)| (line == PAUSE).then_some(start))
                    {
                        remaining.drain(pos..pos + PAUSE.len());
                        let _ = std::fs::write(&todo, &remaining);
                    }
                    return Err(err);
                }
                return Ok(true);
            }
        }
        self.rebase_continue()?;
        Ok(todo.try_exists().unwrap_or(false))
    }
}
