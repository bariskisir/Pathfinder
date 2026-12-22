use crate::error::{GitError, GitResult};
use crate::interactive_rebase::RebaseAction;
use crate::repo::GitRepository;
use crate::runner::GitCommandSpec;

impl GitRepository {
    /// Edits the commit message of HEAD or ANY ancestor commit cleanly.
    pub fn edit_commit_message(&self, rev: &str, new_message: &str) -> GitResult<()> {
        if new_message.trim().is_empty() {
            return Err(GitError::InvalidInput(
                "commit message cannot be empty".to_string(),
            ));
        }
        let target_sha = self.resolve_full_sha(rev)?;
        let head_sha = self.resolve_full_sha("HEAD")?;
        if target_sha == head_sha {
            self.edit_last_commit_message(new_message)?;
            return Ok(());
        }
        let base = self.rebase_base_for_commit(&target_sha)?;
        let mut items = self.prepare_interactive_rebase(&base)?;
        let Some(entry) = items.iter_mut().find(|i| i.hash == target_sha) else {
            return Err(GitError::InvalidInput(format!(
                "commit `{rev}` is not on current branch history"
            )));
        };
        entry.action = RebaseAction::Reword;
        entry.new_message = Some(new_message.to_string());
        self.execute_interactive_rebase(&base, &items, true)
    }

    /// Edits the author (`Name <email>`) of HEAD or ANY ancestor commit cleanly.
    pub fn edit_commit_author(&self, rev: &str, name: &str, email: &str) -> GitResult<()> {
        let name = name.trim();
        let email = email.trim();
        if name.is_empty() || email.is_empty() {
            return Err(GitError::InvalidInput(
                "author name and email cannot be empty".to_string(),
            ));
        }
        let author_spec = format!("{name} <{email}>");
        let target_sha = self.resolve_full_sha(rev)?;
        let head_sha = self.resolve_full_sha("HEAD")?;
        if target_sha == head_sha {
            self.runner.run(&GitCommandSpec::new(
                &self.root,
                [
                    "commit",
                    "--amend",
                    "--no-edit",
                    &format!("--author={author_spec}"),
                ],
            ))?;
            return Ok(());
        }
        let base = self.rebase_base_for_commit(&target_sha)?;
        self.execute_edit_author_rebase(&base, &target_sha, &author_spec)
    }

    /// Squashes `rev` into its immediate parent commit with the provided combined message.
    pub fn squash_commit_into_parent(&self, rev: &str, new_message: &str) -> GitResult<()> {
        if new_message.trim().is_empty() {
            return Err(GitError::InvalidInput(
                "squashed commit message cannot be empty".to_string(),
            ));
        }
        let target_sha = self.resolve_full_sha(rev)?;
        let parent_sha = self
            .resolve_full_sha(&format!("{target_sha}^"))
            .map_err(|_| {
                GitError::InvalidInput("cannot squash root commit (no parent commit)".to_string())
            })?;
        let base = self.rebase_base_for_commit(&parent_sha)?;
        let mut items = self.prepare_interactive_rebase(&base)?;
        let Some(pos) = items.iter().position(|i| i.hash == target_sha) else {
            return Err(GitError::InvalidInput(format!(
                "commit `{rev}` is not on current branch history"
            )));
        };
        if pos == 0 {
            return Err(GitError::InvalidInput(
                "cannot squash commit without preceding parent".to_string(),
            ));
        }
        items[pos].action = RebaseAction::Squash;
        items[pos].new_message = Some(new_message.to_string());
        self.execute_interactive_rebase(&base, &items, true)
    }

    /// Squashes all commits from `oldest_rev..=HEAD` into a single commit with `new_message`.
    pub fn squash_commits_to_head(&self, oldest_rev: &str, new_message: &str) -> GitResult<()> {
        if new_message.trim().is_empty() {
            return Err(GitError::InvalidInput(
                "squashed commit message cannot be empty".to_string(),
            ));
        }
        let oldest_sha = self.resolve_full_sha(oldest_rev)?;
        let base = self.rebase_base_for_commit(&oldest_sha)?;
        let mut items = self.prepare_interactive_rebase(&base)?;
        if !items.iter().any(|i| i.hash == oldest_sha) {
            return Err(GitError::InvalidInput(format!(
                "commit `{oldest_rev}` is not on current branch history"
            )));
        }
        if items.len() < 2 {
            return Err(GitError::InvalidInput(
                "select at least two commits to squash".to_string(),
            ));
        }
        let last_idx = items.len() - 1;
        for (idx, item) in items.iter_mut().enumerate().skip(1) {
            if idx == last_idx {
                item.action = RebaseAction::Squash;
                item.new_message = Some(new_message.to_string());
            } else {
                item.action = RebaseAction::Fixup;
            }
        }
        self.execute_interactive_rebase(&base, &items, true)
    }

    /// Pushes commits up to `rev` onto `<remote>/<target_branch>`.
    pub fn push_up_to_commit(
        &self,
        remote: &str,
        rev: &str,
        target_branch: &str,
        force_with_lease: bool,
    ) -> GitResult<()> {
        let remote = remote.trim();
        let target_branch = target_branch.trim();
        if remote.is_empty() || target_branch.is_empty() {
            return Err(GitError::InvalidInput(
                "remote and target branch cannot be empty".to_string(),
            ));
        }
        let mut args = vec!["push".to_string()];
        if force_with_lease {
            args.push("--force-with-lease".to_string());
        }
        args.push(remote.to_string());
        args.push(format!("{rev}:refs/heads/{target_branch}"));
        self.runner.run(&GitCommandSpec::new(&self.root, args))?;
        Ok(())
    }

    /// Returns `true` if `rev` is reachable from at least one remote-tracking branch.
    pub fn is_commit_published(&self, rev: &str) -> GitResult<bool> {
        let sha = self.resolve_full_sha(rev)?;
        let out = self.runner.run_raw(
            &GitCommandSpec::new(
                &self.root,
                ["--no-optional-locks", "branch", "-r", "--contains", &sha],
            )
            .silent(),
        )?;
        Ok(out.success && !out.stdout_lossy().trim().is_empty())
    }

    /// Starts an interactive rebase pausing (`edit`) at `rev` so the commit can be modified.
    pub fn start_modify_commit(&self, rev: &str) -> GitResult<()> {
        let target_sha = self.resolve_full_sha(rev)?;
        let base = self.rebase_base_for_commit(&target_sha)?;
        let mut items = self.prepare_interactive_rebase(&base)?;
        let Some(entry) = items.iter_mut().find(|i| i.hash == target_sha) else {
            return Err(GitError::InvalidInput(format!(
                "commit `{rev}` is not on current branch history"
            )));
        };
        entry.action = RebaseAction::Edit;
        self.execute_interactive_rebase(&base, &items, false)
    }

    /// Pauses an interactive rebase at `rev` and resets its changes into the working tree so it
    /// can be split across multiple new commits.
    pub fn start_split_commit(&self, rev: &str) -> GitResult<()> {
        let target_sha = self.resolve_full_sha(rev)?;
        self.resolve_full_sha(&format!("{target_sha}^"))
            .map_err(|_| {
                GitError::InvalidInput("cannot split root commit (no parent commit)".to_string())
            })?;
        self.start_modify_commit(&target_sha)?;
        self.runner
            .run(&GitCommandSpec::new(&self.root, ["reset", "HEAD^"]))?;
        Ok(())
    }
}
