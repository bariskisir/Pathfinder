use crate::repo::CloneDestStatus;
use std::fs;
use std::path::{Path, PathBuf};

/// Derives a clean default local directory name from a Git repository URL or local path.
/// Examples:
/// - `git@ssh.bitbucket.org:bariskisir/testfinder.git` -> `testfinder`
/// - `https://github.com/org/my-repo/` -> `my-repo`
/// - `C:\repos\alpha` -> `alpha`
pub fn derive_repo_dir_name(url_or_path: &str) -> String {
    let trimmed = url_or_path.trim().trim_end_matches(['/', '\\']);
    if trimmed.is_empty() {
        return String::new();
    }
    let last_seg = trimmed
        .rsplit(['/', '\\', ':'])
        .next()
        .unwrap_or(trimmed)
        .trim();
    let without_git = last_seg.strip_suffix(".git").unwrap_or(last_seg);
    without_git
        .chars()
        .filter(|c| !matches!(c, '<' | '>' | ':' | '"' | '|' | '?' | '*'))
        .collect::<String>()
        .trim()
        .to_string()
}

/// Validates a target directory before cloning into it.
pub fn validate_clone_destination(dest: &Path) -> CloneDestStatus {
    if dest.as_os_str().is_empty() {
        return CloneDestStatus::InvalidPath;
    }
    if !dest.exists() {
        return CloneDestStatus::Ready;
    }
    if !dest.is_dir() {
        return CloneDestStatus::InvalidPath;
    }
    if dest.join(".git").exists() {
        return CloneDestStatus::ExistingGitRepo;
    }
    match fs::read_dir(dest) {
        Ok(mut iter) => {
            if iter.next().is_some() {
                CloneDestStatus::NonEmptyDir
            } else {
                CloneDestStatus::Ready
            }
        }
        Err(_) => CloneDestStatus::InvalidPath,
    }
}

/// Recursively scans `root_dir` up to `max_depth` looking for Git repositories
/// (directories containing a `.git` directory or file), skipping heavy dependency/build dirs.
pub fn scan_git_repositories(root_dir: &Path, max_depth: usize) -> Vec<PathBuf> {
    fn walk(dir: &Path, depth: usize, max_depth: usize, out: &mut Vec<PathBuf>) {
        if out.len() >= 500 || !dir.is_dir() {
            return;
        }
        if dir.join(".git").exists() {
            out.push(dir.to_path_buf());
            return;
        }
        if depth >= max_depth {
            return;
        }
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let p = entry.path();
            if !p.is_dir() {
                continue;
            }
            let Some(name) = p.file_name().and_then(|s| s.to_str()) else {
                continue;
            };
            if name.starts_with('.')
                || matches!(
                    name,
                    "node_modules"
                        | "target"
                        | "dist"
                        | "build"
                        | "out"
                        | "__pycache__"
                        | "vendor"
                        | "venv"
                )
            {
                continue;
            }
            walk(&p, depth + 1, max_depth, out);
        }
    }

    let mut found = Vec::new();
    walk(root_dir, 0, max_depth, &mut found);
    found.sort();
    found
}
