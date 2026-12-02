use crate::error::{GitError, GitResult};
use crate::repo::{CommitOptions, GitRepository};
use crate::runner::GitCommandSpec;

impl GitRepository {
    pub fn commit(&self, opts: &CommitOptions) -> GitResult<String> {
        if opts.message.trim().is_empty() && !opts.amend {
            return Err(GitError::InvalidInput(
                "commit message cannot be empty".to_string(),
            ));
        }
        let mut args = vec!["commit".to_string()];
        if opts.amend {
            args.push("--amend".to_string());
        }
        if opts.signoff {
            args.push("--signoff".to_string());
        }
        if opts.no_verify {
            args.push("--no-verify".to_string());
        }
        if opts.gpg_sign {
            args.push("-S".to_string());
        }
        if opts.allow_empty {
            args.push("--allow-empty".to_string());
        }
        if opts.message.trim().is_empty() && opts.amend {
            args.push("--no-edit".to_string());
        } else {
            args.push("-F".to_string());
            args.push("-".to_string());
        }

        let mut spec = GitCommandSpec::new(&self.root, args);
        if !opts.message.trim().is_empty() {
            spec = spec.with_stdin(opts.message.as_bytes().to_vec());
        }
        self.runner.run(&spec)?;
        let sha = self
            .runner
            .run(&GitCommandSpec::new(&self.root, ["rev-parse", "HEAD"]).silent())?;
        Ok(sha.stdout_lossy().trim().to_string())
    }

    pub fn edit_last_commit_message(&self, new_message: &str) -> GitResult<String> {
        if new_message.trim().is_empty() {
            return Err(GitError::InvalidInput(
                "commit message cannot be empty".to_string(),
            ));
        }
        self.commit(&CommitOptions {
            message: new_message.to_string(),
            amend: true,
            ..Default::default()
        })
    }

    pub fn undo_last_commit(&self) -> GitResult<()> {
        let has_parent = self
            .runner
            .run_raw(
                &GitCommandSpec::new(&self.root, ["rev-parse", "--verify", "HEAD~1"]).silent(),
            )?
            .success;
        if has_parent {
            self.runner.run(&GitCommandSpec::new(
                &self.root,
                ["reset", "--soft", "HEAD~1"],
            ))?;
        } else {
            self.runner.run(&GitCommandSpec::new(
                &self.root,
                ["update-ref", "-d", "HEAD"],
            ))?;
        }
        Ok(())
    }

    pub fn last_commit_message(&self) -> GitResult<String> {
        self.commit_full_message("HEAD")
    }

    /// Reads the complete commit message (subject + body) for any commit ref/hash.
    pub fn commit_full_message(&self, rev: &str) -> GitResult<String> {
        let out = self
            .runner
            .run(&GitCommandSpec::new(&self.root, ["log", "-1", "--pretty=%B", rev]).silent())?;
        Ok(out.stdout_lossy().trim_end().to_string())
    }

    /// Reads `(author_name, author_email)` for any commit ref/hash.
    pub fn commit_author(&self, rev: &str) -> GitResult<(String, String)> {
        let out = self.runner.run(
            &GitCommandSpec::new(&self.root, ["log", "-1", "--format=%an\x1f%ae", rev]).silent(),
        )?;
        let raw = out.stdout_lossy();
        let trimmed = raw.trim();
        let (name, email) = trimmed.split_once('\x1f').unwrap_or((trimmed, ""));
        Ok((name.to_string(), email.to_string()))
    }

    pub(super) fn resolve_full_sha(&self, rev: &str) -> GitResult<String> {
        let out = self
            .runner
            .run(&GitCommandSpec::new(&self.root, ["rev-parse", "--verify", rev]).silent())?;
        Ok(out.stdout_lossy().trim().to_string())
    }

    pub(super) fn rebase_base_for_commit(&self, full_sha: &str) -> GitResult<String> {
        let parent_spec = format!("{full_sha}^");
        let check = self.runner.run_raw(
            &GitCommandSpec::new(&self.root, ["rev-parse", "--verify", &parent_spec]).silent(),
        )?;
        if check.success {
            Ok(check.stdout_lossy().trim().to_string())
        } else {
            Ok("--root".to_string())
        }
    }
}
