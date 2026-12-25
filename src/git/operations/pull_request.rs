use crate::git::error::{GitError, GitResult};
use crate::git::repo::GitRepository;
use crate::git::runner::GitCommandSpec;
use std::path::Path;

impl GitRepository {
    fn ensure_clean_tracked_worktree(&self) -> GitResult<()> {
        let status = self.status(false)?;
        let has_tracked_dirty = status
            .entries
            .iter()
            .any(|f| f.is_conflict || f.is_staged() || (f.is_unstaged() && !f.is_untracked()));
        if has_tracked_dirty {
            return Err(GitError::InvalidInput(
                "working tree has uncommitted changes; commit, stash, or test in a worktree".to_string(),
            ));
        }
        Ok(())
    }

    pub fn fetch_pull_request_head(&self, remote: &str, pr_number: u64) -> GitResult<()> {
        let remote_name = remote.trim();
        if remote_name.is_empty() || pr_number == 0 {
            return Err(GitError::InvalidInput("valid remote and pull request number are required".to_string()));
        }
        let refspec = format!("refs/pull/{pr_number}/head");
        self.runner().run(&GitCommandSpec::new(self.root(), ["fetch", remote_name, &refspec]))?;
        Ok(())
    }

    pub fn fetch_and_checkout_pull_request(
        &self,
        remote: &str,
        pr_number: u64,
        local_branch: &str,
    ) -> GitResult<()> {
        let branch = local_branch.trim();
        if branch.is_empty() {
            return Err(GitError::InvalidInput("local branch name cannot be empty".to_string()));
        }
        self.ensure_clean_tracked_worktree()?;
        self.fetch_pull_request_head(remote, pr_number)?;
        self.runner().run(&GitCommandSpec::new(self.root(), ["checkout", "-B", branch, "FETCH_HEAD"]))?;
        Ok(())
    }

    pub fn add_pull_request_worktree(
        &self,
        remote: &str,
        pr_number: u64,
        local_branch: &str,
        worktree_path: &Path,
    ) -> GitResult<()> {
        let branch = local_branch.trim();
        if branch.is_empty() {
            return Err(GitError::InvalidInput("local branch name cannot be empty".to_string()));
        }
        self.fetch_pull_request_head(remote, pr_number)?;
        let wt = worktree_path.to_string_lossy().into_owned();
        self.runner()
            .run(&GitCommandSpec::new(self.root(), ["worktree", "add", "-B", branch, &wt, "FETCH_HEAD"]))?;
        Ok(())
    }

    pub fn cleanup_pull_request_branch(&self, pr_branch: &str, return_branch: &str) -> GitResult<()> {
        let pr_b = pr_branch.trim();
        let ret_b = return_branch.trim();
        if pr_b.is_empty() || ret_b.is_empty() || pr_b == ret_b {
            return Err(GitError::InvalidInput("valid pull request and return branches are required".to_string()));
        }
        self.ensure_clean_tracked_worktree()?;
        self.checkout(ret_b)?;
        self.delete_branch(pr_b, true)?;
        Ok(())
    }
}
