use notify::{Config, Event, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::{Component, Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WatchSignal {
    RepoChanged(PathBuf),
}

/// Cross-platform debounced filesystem watcher for Git working trees.
/// Filters out noisy build/dependency trees (`node_modules`, `target`, `dist`, etc.)
/// and `.git/objects`, `.git/logs`, `*.lock` churn while preserving `.git/HEAD`,
/// `.git/index`, `.git/refs`, and source working-tree edits.
pub struct RepoWatcher {
    _watcher: RecommendedWatcher,
    rx: Receiver<WatchSignal>,
}

impl RepoWatcher {
    pub fn watch(repo_root: impl Into<PathBuf>, debounce: Duration) -> notify::Result<Self> {
        let root = repo_root.into();
        let root_for_cb = root.clone();
        // Bounded channel of size 1 collapses massive filesystem event bursts (e.g. build tools)
        // into a single notification with zero unbounded queue growth.
        let (tx, rx) = mpsc::sync_channel(1);
        let last_emit = std::sync::Mutex::new(Instant::now() - debounce);

        let mut watcher = RecommendedWatcher::new(
            move |res: notify::Result<Event>| {
                if let Ok(event) = res {
                    let relevant = event
                        .paths
                        .iter()
                        .any(|p| is_relevant_repo_path(&root_for_cb, p));
                    if !relevant {
                        return;
                    }
                    let Ok(mut guard) = last_emit.try_lock() else {
                        return;
                    };
                    let now = Instant::now();
                    if now.duration_since(*guard) >= debounce {
                        *guard = now;
                        let _ = tx.try_send(WatchSignal::RepoChanged(root_for_cb.clone()));
                    }
                }
            },
            Config::default(),
        )?;

        watcher.watch(&root, RecursiveMode::Recursive)?;
        Ok(Self {
            _watcher: watcher,
            rx,
        })
    }

    pub fn try_recv(&self) -> Option<WatchSignal> {
        self.rx.try_recv().ok()
    }

    /// Drains all queued change notifications in one pass so bursts of filesystem
    /// events collapse into a single asynchronous repository refresh.
    pub fn drain_changed(&self) -> bool {
        let mut changed = false;
        while self.rx.try_recv().is_ok() {
            changed = true;
        }
        changed
    }

    pub fn recv_timeout(&self, timeout: Duration) -> Option<WatchSignal> {
        self.rx.recv_timeout(timeout).ok()
    }
}

const IGNORED_NOISE_DIRS: &[&str] = &[
    "node_modules",
    "target",
    "dist",
    "build",
    "out",
    ".next",
    ".nuxt",
    ".venv",
    "venv",
    "__pycache__",
    ".cache",
    ".gradle",
    ".idea",
    ".cargo",
    "vendor",
    "Pods",
    ".pytest_cache",
    ".mypy_cache",
    ".ruff_cache",
    ".turbo",
    ".parcel-cache",
    ".svelte-kit",
];

pub fn is_relevant_repo_path(repo_root: &Path, path: &Path) -> bool {
    let rel = path.strip_prefix(repo_root).unwrap_or(path);
    let mut comps = rel.components();

    let Some(first) = comps.next() else {
        return false;
    };

    if first.as_os_str() == ".git" {
        let Some(second) = comps.next() else {
            return false;
        };
        let second_str = second.as_os_str().to_string_lossy();
        if second_str.ends_with(".lock") {
            return false;
        }
        return matches!(
            second_str.as_ref(),
            "HEAD" | "index" | "refs" | "MERGE_HEAD" | "REBASE_HEAD" | "packed-refs"
        );
    }

    // Check first and all remaining components for high-churn build/dependency directories
    // or transient lock/swap files.
    for comp in std::iter::once(first).chain(comps) {
        if let Component::Normal(os) = comp {
            let s = os.to_string_lossy();
            if IGNORED_NOISE_DIRS.contains(&s.as_ref()) {
                return false;
            }
            if s.ends_with(".tmp") || s.ends_with(".swp") || s.ends_with(".lock") {
                return false;
            }
        }
    }

    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_high_churn_build_and_git_internal_paths() {
        let root = Path::new("/repo");
        // Noisy dirs MUST be ignored to keep CPU idle on large repos
        assert!(!is_relevant_repo_path(
            root,
            Path::new("/repo/node_modules/pkg/index.js")
        ));
        assert!(!is_relevant_repo_path(
            root,
            Path::new("/repo/target/debug/build.o")
        ));
        assert!(!is_relevant_repo_path(
            root,
            Path::new("/repo/packages/web/.next/cache/chunk.js")
        ));
        assert!(!is_relevant_repo_path(
            root,
            Path::new("/repo/.git/objects/aa/123456")
        ));
        assert!(!is_relevant_repo_path(
            root,
            Path::new("/repo/.git/logs/HEAD")
        ));
        assert!(!is_relevant_repo_path(
            root,
            Path::new("/repo/.git/index.lock")
        ));

        // Relevant source & Git state paths MUST trigger refresh
        assert!(is_relevant_repo_path(root, Path::new("/repo/src/main.rs")));
        assert!(is_relevant_repo_path(root, Path::new("/repo/.git/HEAD")));
        assert!(is_relevant_repo_path(root, Path::new("/repo/.git/index")));
        assert!(is_relevant_repo_path(
            root,
            Path::new("/repo/.git/refs/heads/main")
        ));
    }
}
