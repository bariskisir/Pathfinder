//! Debounced cross-platform filesystem watcher for Git repositories.
//!
//! Filters noisy build/dependency directories and `.git/objects`/`logs`/`*.lock` churn while
//! surfacing source edits and Git ref/index mutations without blocking the UI thread.

use crate::error::GitResult;
use notify::Config;
use notify::Event;
use notify::RecommendedWatcher;
use notify::RecursiveMode;
use notify::Watcher;
use std::path::Component;
use std::path::Path;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
use std::sync::mpsc;
use std::sync::mpsc::Receiver;
use std::time::Duration;
use std::time::Instant;

/// Event emitted when a watched repository experiences a relevant filesystem mutation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WatchSignal {
    /// Repository at the given root path should refresh its status.
    RepoChanged(PathBuf),
}

/// Cross-platform debounced filesystem watcher for Git working trees.
/// Filters out noisy build/dependency trees and `.git/objects`/`logs`/`*.lock` churn
/// while preserving `.git/HEAD`, `.git/index`, `.git/refs`, and source edits.
pub struct RepoWatcher {
    _watcher: RecommendedWatcher,
    rx: Receiver<WatchSignal>,
    dirty: Arc<AtomicBool>,
}

impl RepoWatcher {
    /// Starts watching `repo_root` recursively with the specified debounce window.
    pub fn watch(repo_root: impl Into<PathBuf>, debounce: Duration) -> GitResult<Self> {
        let root = repo_root.into();
        let root_for_cb = root.clone();
        let (tx, rx) = mpsc::sync_channel(1);
        let dirty = Arc::new(AtomicBool::new(false));
        let dirty_cb = Arc::clone(&dirty);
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
                    // Record trailing burst events even inside the debounce window.
                    dirty_cb.store(true, Ordering::Release);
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
            dirty,
        })
    }

    pub fn try_recv(&self) -> Option<WatchSignal> {
        let sig = self.rx.try_recv().ok()?;
        self.dirty.store(false, Ordering::Release);
        Some(sig)
    }

    /// Drains all queued change notifications (including trailing burst events).
    pub fn drain_changed(&self) -> bool {
        let mut changed = self.dirty.swap(false, Ordering::AcqRel);
        while self.rx.try_recv().is_ok() {
            changed = true;
        }
        changed
    }

    /// Blocks until the next relevant filesystem change arrives (or returns `None` on channel close).
    pub fn recv_changed(&self) -> Option<WatchSignal> {
        let sig = self.rx.recv().ok()?;
        self.dirty.store(false, Ordering::Release);
        Some(sig)
    }

    /// Waits up to `timeout` for the next relevant filesystem change.
    pub fn recv_timeout(&self, timeout: Duration) -> Option<WatchSignal> {
        let sig = self.rx.recv_timeout(timeout).ok()?;
        self.dirty.store(false, Ordering::Release);
        Some(sig)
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
        if path.extension().is_some_and(|ext| ext == "lock") {
            return false;
        }
        let second_str = second.as_os_str().to_string_lossy();
        return matches!(
            second_str.as_ref(),
            "HEAD"
                | "index"
                | "refs"
                | "MERGE_HEAD"
                | "REBASE_HEAD"
                | "CHERRY_PICK_HEAD"
                | "REVERT_HEAD"
                | "BISECT_LOG"
                | "rebase-merge"
                | "rebase-apply"
                | "packed-refs"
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
        for noisy in [
            "/repo/node_modules/pkg/index.js",
            "/repo/target/debug/build.o",
            "/repo/packages/web/.next/cache/chunk.js",
            "/repo/.git/objects/aa/123456",
            "/repo/.git/logs/HEAD",
            "/repo/.git/index.lock",
        ] {
            assert!(!is_relevant_repo_path(root, Path::new(noisy)), "{noisy}");
        }
        for relevant in [
            "/repo/src/main.rs",
            "/repo/.git/HEAD",
            "/repo/.git/index",
            "/repo/.git/refs/heads/main",
            "/repo/.git/CHERRY_PICK_HEAD",
            "/repo/.git/rebase-merge/git-rebase-todo",
        ] {
            assert!(
                is_relevant_repo_path(root, Path::new(relevant)),
                "{relevant}"
            );
        }
    }
}
