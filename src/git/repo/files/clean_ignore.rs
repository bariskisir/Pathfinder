use crate::git::error::{GitError, GitResult};
use crate::git::repo::GitRepository;
use crate::git::runner::GitCommandSpec;
use std::fs::{self, OpenOptions};
use std::io::Write;

impl GitRepository {
    pub fn discard_files(&self, paths: &[String]) -> GitResult<()> {
        if paths.is_empty() {
            return Ok(());
        }
        let mut args = vec!["checkout".to_string(), "--".to_string()];
        args.extend(paths.iter().cloned());
        self.runner.run(&GitCommandSpec::new(&self.root, args).literal_paths())?;
        Ok(())
    }

    pub fn discard_files_to_head(&self, paths: &[String]) -> GitResult<()> {
        if paths.is_empty() {
            return Ok(());
        }
        let mut args = vec!["checkout".to_string(), "HEAD".to_string(), "--".to_string()];
        args.extend(paths.iter().cloned());
        self.runner.run(&GitCommandSpec::new(&self.root, args).literal_paths())?;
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

    pub fn add_ignore_rule(&self, pattern: &str, local_exclude: bool) -> GitResult<()> {
        let trimmed = pattern.trim();
        if trimmed.is_empty() {
            return Err(GitError::InvalidInput("ignore pattern is empty".to_string()));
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
            return Err(GitError::InvalidInput("gitattribute rule is empty".to_string()));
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
