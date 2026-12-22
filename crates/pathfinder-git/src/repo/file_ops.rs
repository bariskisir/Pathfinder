use crate::error::{GitError, GitResult};
use crate::repo::GitRepository;
use crate::runner::GitCommandSpec;
use std::fs;

impl GitRepository {
    pub fn set_assume_unchanged(&self, paths: &[String], enabled: bool) -> GitResult<()> {
        if paths.is_empty() {
            return Ok(());
        }
        let flag = if enabled {
            "--assume-unchanged"
        } else {
            "--no-assume-unchanged"
        };
        let mut args = vec![
            "update-index".to_string(),
            flag.to_string(),
            "--".to_string(),
        ];
        args.extend(paths.iter().cloned());
        self.runner.run(&GitCommandSpec::new(&self.root, args))?;
        Ok(())
    }

    pub fn set_skip_worktree(&self, paths: &[String], enabled: bool) -> GitResult<()> {
        if paths.is_empty() {
            return Ok(());
        }
        let flag = if enabled {
            "--skip-worktree"
        } else {
            "--no-skip-worktree"
        };
        let mut args = vec![
            "update-index".to_string(),
            flag.to_string(),
            "--".to_string(),
        ];
        args.extend(paths.iter().cloned());
        self.runner.run(&GitCommandSpec::new(&self.root, args))?;
        Ok(())
    }

    pub fn remove_from_index(&self, paths: &[String]) -> GitResult<()> {
        if paths.is_empty() {
            return Ok(());
        }
        let mut args = vec!["rm".to_string(), "--cached".to_string(), "--".to_string()];
        args.extend(paths.iter().cloned());
        self.runner.run(&GitCommandSpec::new(&self.root, args))?;
        Ok(())
    }

    /// Renames or moves a tracked file (`git mv`) or untracked file (`fs::rename`).
    pub fn rename_file(&self, old_rel: &str, new_rel: &str) -> GitResult<()> {
        let old_rel = old_rel.trim();
        let new_rel = new_rel.trim();
        if old_rel.is_empty() || new_rel.is_empty() {
            return Err(GitError::InvalidInput(
                "source and destination paths cannot be empty".to_string(),
            ));
        }
        if old_rel == new_rel {
            return Ok(());
        }
        let new_full = self.root.join(new_rel);
        if let Some(parent) = new_full.parent() {
            fs::create_dir_all(parent)?;
        }
        let is_tracked = self
            .runner
            .run_raw(
                &GitCommandSpec::new(&self.root, ["ls-files", "--error-unmatch", "--", old_rel])
                    .silent(),
            )?
            .success;
        if is_tracked {
            self.runner.run(&GitCommandSpec::new(
                &self.root,
                ["mv", "--", old_rel, new_rel],
            ))?;
        } else {
            let old_full = self.root.join(old_rel);
            fs::rename(old_full, new_full)?;
        }
        Ok(())
    }

    /// Deletes tracked files (`git rm -f`) and/or untracked files from disk cleanly.
    pub fn delete_files(&self, paths: &[String]) -> GitResult<()> {
        if paths.is_empty() {
            return Ok(());
        }
        let mut tracked = Vec::new();
        let mut untracked = Vec::new();
        for rel in paths {
            let is_tracked = self
                .runner
                .run_raw(
                    &GitCommandSpec::new(&self.root, ["ls-files", "--error-unmatch", "--", rel])
                        .silent(),
                )?
                .success;
            if is_tracked {
                tracked.push(rel.clone());
            } else {
                untracked.push(rel.clone());
            }
        }
        if !tracked.is_empty() {
            let mut args = vec!["rm".to_string(), "-f".to_string(), "--".to_string()];
            args.extend(tracked);
            self.runner.run(&GitCommandSpec::new(&self.root, args))?;
        }
        if !untracked.is_empty() {
            self.delete_untracked_files(&untracked)?;
        }
        Ok(())
    }

    /// Sets or clears the POSIX executable permission bit (`+x` / `-x`) for `path` in the index.
    pub fn set_executable_flag(&self, path: &str, executable: bool) -> GitResult<()> {
        let trimmed = path.trim();
        if trimmed.is_empty() {
            return Err(crate::error::GitError::InvalidInput(
                "file path cannot be empty".to_string(),
            ));
        }
        let chmod = if executable {
            "--chmod=+x"
        } else {
            "--chmod=-x"
        };
        self.runner.run(&GitCommandSpec::new(
            &self.root,
            ["update-index", chmod, "--", trimmed],
        ))?;
        Ok(())
    }
}
