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
}
