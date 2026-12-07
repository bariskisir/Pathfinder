use crate::error::{GitError, GitResult};
use crate::repo::GitRepository;
use crate::runner::GitCommandSpec;
use std::fs::{self, OpenOptions};
use std::io::Write;

impl GitRepository {
    pub fn discard_files(&self, paths: &[String]) -> GitResult<()> {
        if paths.is_empty() {
            return Ok(());
        }
        let mut args = vec!["checkout".to_string(), "--".to_string()];
        args.extend(paths.iter().cloned());
        self.runner.run(&GitCommandSpec::new(&self.root, args))?;
        Ok(())
    }

    /// Discards both staged (Index) and local (Working Tree) modifications back to `HEAD`.
    pub fn discard_files_to_head(&self, paths: &[String]) -> GitResult<()> {
        if paths.is_empty() {
            return Ok(());
        }
        let mut args = vec!["checkout".to_string(), "HEAD".to_string(), "--".to_string()];
        args.extend(paths.iter().cloned());
        self.runner.run(&GitCommandSpec::new(&self.root, args))?;
        Ok(())
    }

    pub fn delete_untracked_files(&self, paths: &[String]) -> GitResult<()> {
        for rel in paths {
            let full = self.root.join(rel);
            if full.is_dir() {
                fs::remove_dir_all(&full)?;
            } else if full.exists() {
                fs::remove_file(&full)?;
            }
        }
        Ok(())
    }

    /// Dry-run preview (`git clean -n`) listing paths that would be deleted.
    pub fn clean_preview(
        &self,
        include_directories: bool,
        include_ignored: bool,
    ) -> GitResult<Vec<String>> {
        let mut args = vec!["clean".to_string(), "-n".to_string()];
        if include_directories {
            args.push("-d".to_string());
        }
        if include_ignored {
            args.push("-x".to_string());
        }
        let out = self
            .runner
            .run(&GitCommandSpec::new(&self.root, args).silent())?;
        Ok(out
            .stdout_lossy()
            .lines()
            .filter_map(|l| {
                l.strip_prefix("Would remove ")
                    .map(|p| p.trim().to_string())
            })
            .collect())
    }

    pub fn clean_working_tree(
        &self,
        include_directories: bool,
        include_ignored: bool,
    ) -> GitResult<()> {
        let mut args = vec!["clean".to_string(), "-f".to_string()];
        if include_directories {
            args.push("-d".to_string());
        }
        if include_ignored {
            args.push("-x".to_string());
        }
        self.runner.run(&GitCommandSpec::new(&self.root, args))?;
        Ok(())
    }

    pub fn add_ignore_rule(&self, pattern: &str, local_exclude: bool) -> GitResult<()> {
        let trimmed = pattern.trim();
        if trimmed.is_empty() {
            return Err(GitError::InvalidInput(
                "ignore pattern is empty".to_string(),
            ));
        }
        let target = if local_exclude {
            let info_dir = self.common_git_dir().join("info");
            fs::create_dir_all(&info_dir)?;
            info_dir.join("exclude")
        } else {
            self.root.join(".gitignore")
        };

        let existing = fs::read_to_string(&target).unwrap_or_default();
        if existing.lines().any(|l| l.trim() == trimmed) {
            return Ok(());
        }
        let mut file = OpenOptions::new().create(true).append(true).open(&target)?;
        if !existing.is_empty() && !existing.ends_with('\n') {
            writeln!(file)?;
        }
        writeln!(file, "{trimmed}")?;
        Ok(())
    }

    pub fn add_gitattribute_rule(&self, rule: &str) -> GitResult<()> {
        let trimmed = rule.trim();
        if trimmed.is_empty() {
            return Err(GitError::InvalidInput(
                "gitattribute rule is empty".to_string(),
            ));
        }
        let target = self.root.join(".gitattributes");
        let existing = fs::read_to_string(&target).unwrap_or_default();
        if existing.lines().any(|l| l.trim() == trimmed) {
            return Ok(());
        }
        let mut file = OpenOptions::new().create(true).append(true).open(&target)?;
        if !existing.is_empty() && !existing.ends_with('\n') {
            writeln!(file)?;
        }
        writeln!(file, "{trimmed}")?;
        Ok(())
    }

    /// Reads `.gitignore` or `.git/info/exclude` content for direct editing.
    pub fn read_ignore_file(&self, local_exclude: bool) -> GitResult<String> {
        let target = if local_exclude {
            self.common_git_dir().join("info").join("exclude")
        } else {
            self.root.join(".gitignore")
        };
        if !target.exists() {
            return Ok(String::new());
        }
        Ok(fs::read_to_string(target)?)
    }

    /// Writes updated content back to `.gitignore` or `.git/info/exclude`.
    pub fn write_ignore_file(&self, content: &str, local_exclude: bool) -> GitResult<()> {
        let target = if local_exclude {
            let info_dir = self.common_git_dir().join("info");
            fs::create_dir_all(&info_dir)?;
            info_dir.join("exclude")
        } else {
            self.root.join(".gitignore")
        };
        fs::write(target, content)?;
        Ok(())
    }
}
