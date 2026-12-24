use crate::git::error::{GitError, GitResult};
use crate::git::repo::GitRepository;
use crate::git::runner::GitCommandSpec;
use std::fs;

impl GitRepository {
    pub fn set_assume_unchanged(&self, paths: &[String], enabled: bool) -> GitResult<()> {
        if paths.is_empty() {
            return Ok(());
        }
        let flag = if enabled { "--assume-unchanged" } else { "--no-assume-unchanged" };
        let mut args = vec!["update-index".to_string(), flag.to_string(), "--".to_string()];
        args.extend(paths.iter().cloned());
        self.runner.run(&GitCommandSpec::new(&self.root, args).literal_paths())?;
        Ok(())
    }

    pub fn set_skip_worktree(&self, paths: &[String], enabled: bool) -> GitResult<()> {
        if paths.is_empty() {
            return Ok(());
        }
        let flag = if enabled { "--skip-worktree" } else { "--no-skip-worktree" };
        let mut args = vec!["update-index".to_string(), flag.to_string(), "--".to_string()];
        args.extend(paths.iter().cloned());
        self.runner.run(&GitCommandSpec::new(&self.root, args).literal_paths())?;
        Ok(())
    }

    pub fn remove_from_index(&self, paths: &[String]) -> GitResult<()> {
        if paths.is_empty() {
            return Ok(());
        }
        let mut args = vec!["rm".to_string(), "--cached".to_string(), "--".to_string()];
        args.extend(paths.iter().cloned());
        self.runner.run(&GitCommandSpec::new(&self.root, args).literal_paths())?;
        Ok(())
    }

    pub(super) fn checked_file_path(&self, rel: &str) -> GitResult<std::path::PathBuf> {
        use std::path::{Component, Path};
        let invalid = || GitError::InvalidInput("invalid working tree path".into());
        let path = Path::new(rel);
        if rel.trim().is_empty()
            || path
                .components()
                .any(|part| !matches!(part, Component::Normal(name) if !name.eq_ignore_ascii_case(".git")))
        {
            return Err(invalid());
        }
        let mut parent = self.root.clone();
        for part in path.parent().ok_or_else(invalid)?.components() {
            parent.push(part);
            match fs::symlink_metadata(&parent) {
                Ok(meta) if meta.is_dir() && parent.canonicalize()?.starts_with(self.root.canonicalize()?) => {}
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => break,
                Err(err) => return Err(err.into()),
                _ => return Err(invalid()),
            }
        }
        Ok(self.root.join(path))
    }

    pub(super) fn move_tracked(&self, from: &str, to: &str) -> GitResult<()> {
        if self.root.join(to).symlink_metadata().is_ok() {
            return Err(std::io::Error::from(std::io::ErrorKind::AlreadyExists).into());
        }
        self.runner.run(&GitCommandSpec::new(&self.root, ["mv", "--", from, to]))?;
        Ok(())
    }

    pub fn rename_file(&self, old_rel: &str, new_rel: &str) -> GitResult<()> {
        let old_full = self.checked_file_path(old_rel)?;
        let new_full = self.checked_file_path(new_rel)?;
        if old_rel == new_rel {
            return Ok(());
        }
        if new_full.symlink_metadata().is_ok() {
            return Err(std::io::Error::from(std::io::ErrorKind::AlreadyExists).into());
        }
        if let Some(parent) = new_full.parent() {
            fs::create_dir_all(parent)?;
        }
        let tracked = self
            .runner
            .run(&GitCommandSpec::new(&self.root, ["ls-files", "-z", "--", old_rel]).literal_paths().silent())?;
        if tracked.stdout.is_empty() {
            fs::rename(old_full, new_full)?;
        } else {
            self.move_tracked(old_rel, new_rel)?;
        }
        Ok(())
    }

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
                        .literal_paths()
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
            self.runner.run(&GitCommandSpec::new(&self.root, args).literal_paths())?;
        }
        if !untracked.is_empty() {
            self.delete_untracked_files(&untracked)?;
        }
        Ok(())
    }

    pub fn set_executable_flag(&self, path: &str, executable: bool) -> GitResult<()> {
        let trimmed = path.trim();
        if trimmed.is_empty() {
            return Err(crate::git::error::GitError::InvalidInput("file path cannot be empty".to_string()));
        }
        let chmod = if executable { "--chmod=+x" } else { "--chmod=-x" };
        self.runner
            .run(&GitCommandSpec::new(&self.root, ["update-index", chmod, "--", trimmed]).literal_paths())?;
        Ok(())
    }
}
