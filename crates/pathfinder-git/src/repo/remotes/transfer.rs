use crate::error::GitResult;
use crate::repo::{FetchOptions, GitRepository, PullMode, PullOptions, PushOptions};
use crate::runner::GitCommandSpec;

impl GitRepository {
    pub fn fetch(&self, opts: &FetchOptions) -> GitResult<()> {
        let mut args = vec!["fetch".to_string()];
        if opts.all {
            args.push("--all".to_string());
        }
        if opts.prune {
            args.push("--prune".to_string());
        }
        if opts.tags {
            args.push("--tags".to_string());
        }
        if !opts.all
            && let Some(r) = &opts.remote
            && !r.trim().is_empty()
        {
            args.push(r.trim().to_string());
        }
        self.runner.run(&GitCommandSpec::new(&self.root, args))?;
        Ok(())
    }

    pub fn pull(&self, opts: &PullOptions) -> GitResult<()> {
        let mut args = vec!["pull".to_string()];
        match opts.mode {
            Some(PullMode::Rebase) => args.push("--rebase".to_string()),
            Some(PullMode::FastForwardOnly) => args.push("--ff-only".to_string()),
            Some(PullMode::Merge) => args.push("--no-rebase".to_string()),
            None => {}
        }
        if opts.autostash {
            args.push("--autostash".to_string());
        }
        if opts.prune {
            args.push("--prune".to_string());
        }
        if let Some(r) = &opts.remote
            && !r.trim().is_empty()
        {
            args.push(r.trim().to_string());
            if let Some(b) = &opts.branch
                && !b.trim().is_empty()
            {
                args.push(b.trim().to_string());
            }
        }
        self.runner.run(&GitCommandSpec::new(&self.root, args))?;
        Ok(())
    }

    pub fn push(&self, opts: &PushOptions) -> GitResult<()> {
        let mut args = vec!["push".to_string()];
        if opts.set_upstream {
            args.push("--set-upstream".to_string());
        }
        if opts.force {
            args.push("--force".to_string());
        } else if opts.force_with_lease {
            args.push("--force-with-lease".to_string());
        }
        if opts.push_tags {
            args.push("--tags".to_string());
        }
        if let Some(r) = &opts.remote
            && !r.trim().is_empty()
        {
            args.push(r.trim().to_string());
        }
        if let Some(rs) = &opts.refspec
            && !rs.trim().is_empty()
        {
            args.push(rs.trim().to_string());
        }
        self.runner.run(&GitCommandSpec::new(&self.root, args))?;
        Ok(())
    }

    pub fn sync(&self, pull_opts: &PullOptions, push_opts: &PushOptions) -> GitResult<()> {
        self.pull(pull_opts)?;
        self.push(push_opts)?;
        Ok(())
    }

    /// Adjusts shallow clone depth (`--depth=N`) or converts to a full clone (`--unshallow`).
    pub fn fetch_set_depth(&self, remote: Option<&str>, depth: Option<u32>) -> GitResult<()> {
        let mut args = vec!["fetch".to_string()];
        match depth {
            Some(n) if n > 0 => args.push(format!("--depth={n}")),
            _ => args.push("--unshallow".to_string()),
        }
        if let Some(r) = remote
            && !r.trim().is_empty()
        {
            args.push(r.trim().to_string());
        }
        self.runner.run(&GitCommandSpec::new(&self.root, args))?;
        Ok(())
    }

    /// Returns `true` when the repository is currently a shallow clone.
    pub fn is_shallow_repo(&self) -> GitResult<bool> {
        let out = self.runner.run(
            &GitCommandSpec::new(
                &self.root,
                [
                    "--no-optional-locks",
                    "rev-parse",
                    "--is-shallow-repository",
                ],
            )
            .silent(),
        )?;
        Ok(out.stdout_lossy().trim() == "true")
    }

    /// Deepens a shallow clone's history by `deepen` additional commits (`git fetch --deepen=N`).
    pub fn fetch_deepen(&self, remote: Option<&str>, deepen: u32) -> GitResult<()> {
        if deepen == 0 {
            return Err(crate::error::GitError::InvalidInput(
                "fetch deepen count must be greater than zero".to_string(),
            ));
        }
        let mut args = vec!["fetch".to_string(), format!("--deepen={deepen}")];
        if let Some(r) = remote
            && !r.trim().is_empty()
        {
            args.push(r.trim().to_string());
        }
        self.runner.run(&GitCommandSpec::new(&self.root, args))?;
        Ok(())
    }

    /// Converts a shallow clone into a complete history clone (`git fetch --unshallow`).
    pub fn fetch_unshallow(&self, remote: Option<&str>) -> GitResult<()> {
        self.fetch_set_depth(remote, None)
    }

    /// Detects whether raw `git push` stderr indicates a non-fast-forward or
    /// diverged remote branch rejection (such as after amend, rebase, or remote
    /// divergence) where `--force-with-lease` applies.
    ///
    /// Server-side hook / branch-protection rejections (`[remote rejected]`),
    /// existing-tag collisions (`(already exists)`), and network/auth errors
    /// return `false`.
    pub fn is_non_fast_forward_stderr(stderr: &str) -> bool {
        let lower = stderr.to_ascii_lowercase();
        if lower.contains("[remote rejected]") || lower.contains("(already exists)") {
            return false;
        }
        if lower.contains("non-fast-forward")
            || lower.contains("(fetch first)")
            || lower.contains("(stale info)")
            || lower
                .contains("updates were rejected because the tip of your current branch is behind")
            || lower.contains("updates were rejected because a pushed branch tip is behind")
            || lower.contains("updates were rejected because the remote contains work")
            || lower.contains("remote ref updated since checkout")
        {
            return true;
        }
        lower.contains("[rejected]")
            && (lower.contains("fetch first")
                || lower.contains("stale info")
                || lower.contains("behind"))
    }

    /// Returns `true` when `err` is a `git push` failure caused by a rejected
    /// non-fast-forward / diverged remote ref.
    pub fn is_non_fast_forward_push_error(err: &crate::error::GitError) -> bool {
        match err {
            crate::error::GitError::CommandFailed { stderr, .. } => {
                Self::is_non_fast_forward_stderr(stderr)
            }
            crate::error::GitError::NotARepository(_)
            | crate::error::GitError::ConflictDetected(_)
            | crate::error::GitError::InvalidPatch(_)
            | crate::error::GitError::ParseError(_)
            | crate::error::GitError::InvalidInput(_)
            | crate::error::GitError::Io(_)
            | crate::error::GitError::Watcher(_)
            | crate::error::GitError::TimedOut { .. } => false,
        }
    }
}
