use crate::git::{DiffOptions, DiffScope, FileDiff};
use crate::ui::views::overview_ruler::OverviewRulerModel;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant};

pub const DIFF_CACHE_TTL: Duration = Duration::from_secs(60);
pub const DIFF_PREFETCH_RADIUS: usize = 5;
pub const DIFF_CACHE_MAX_ENTRIES: usize = 64;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct WorkingTreeDiffKey {
    pub status_revision: u64,
    pub path: String,
    pub requested_scope: DiffScope,
    pub allow_fallback: bool,
    pub options: DiffOptions,
}

#[derive(Clone)]
pub struct CachedWorkingTreeDiff {
    pub resolved_scope: DiffScope,
    pub diffs: Rc<Vec<FileDiff>>,
    pub eol: Option<&'static str>,
    pub inserted_at: Instant,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CommitDiffKey {
    pub commit_hash: String,
    pub path: String,
    pub options: DiffOptions,
}

#[derive(Clone)]
pub struct CachedCommitDiff {
    pub diffs: Rc<Vec<FileDiff>>,
    pub overview_ruler: Rc<OverviewRulerModel>,
    pub inserted_at: Instant,
}

pub struct DiffPrefetchCache {
    working_tree: HashMap<WorkingTreeDiffKey, CachedWorkingTreeDiff>,
    commits: HashMap<CommitDiffKey, CachedCommitDiff>,
    ttl: Duration,
    max_entries: usize,
}

impl Default for DiffPrefetchCache {
    fn default() -> Self {
        Self::new()
    }
}

impl DiffPrefetchCache {
    pub fn new() -> Self {
        Self::with_limits(DIFF_CACHE_TTL, DIFF_CACHE_MAX_ENTRIES)
    }

    pub fn with_limits(ttl: Duration, max_entries: usize) -> Self {
        Self { working_tree: HashMap::new(), commits: HashMap::new(), ttl, max_entries: max_entries.max(1) }
    }

    fn is_fresh(&self, inserted_at: Instant, now: Instant) -> bool {
        now.saturating_duration_since(inserted_at) < self.ttl
    }

    pub fn get_working_tree(&mut self, key: &WorkingTreeDiffKey, now: Instant) -> Option<CachedWorkingTreeDiff> {
        let fresh = self.working_tree.get(key).is_some_and(|e| self.is_fresh(e.inserted_at, now));
        if !fresh {
            self.working_tree.remove(key);
            return None;
        }
        let entry = self.working_tree.get_mut(key)?;
        entry.inserted_at = now;
        Some(entry.clone())
    }

    pub fn has_fresh_working_tree(&self, key: &WorkingTreeDiffKey, now: Instant) -> bool {
        self.working_tree.get(key).is_some_and(|e| self.is_fresh(e.inserted_at, now))
    }

    pub fn insert_working_tree(
        &mut self,
        key: WorkingTreeDiffKey,
        resolved_scope: DiffScope,
        diffs: Rc<Vec<FileDiff>>,
        eol: Option<&'static str>,
        now: Instant,
    ) {
        self.prune_expired(now);
        self.working_tree.insert(key, CachedWorkingTreeDiff { resolved_scope, diffs, eol, inserted_at: now });
        self.evict_overflow_working_tree();
    }

    pub fn get_commit(&mut self, key: &CommitDiffKey, now: Instant) -> Option<CachedCommitDiff> {
        let fresh = self.commits.get(key).is_some_and(|e| self.is_fresh(e.inserted_at, now));
        if !fresh {
            self.commits.remove(key);
            return None;
        }
        let entry = self.commits.get_mut(key)?;
        entry.inserted_at = now;
        Some(entry.clone())
    }

    pub fn has_fresh_commit(&self, key: &CommitDiffKey, now: Instant) -> bool {
        self.commits.get(key).is_some_and(|e| self.is_fresh(e.inserted_at, now))
    }

    pub fn insert_commit(
        &mut self,
        key: CommitDiffKey,
        diffs: Rc<Vec<FileDiff>>,
        overview_ruler: Rc<OverviewRulerModel>,
        now: Instant,
    ) {
        self.prune_expired(now);
        self.commits.insert(key, CachedCommitDiff { diffs, overview_ruler, inserted_at: now });
        self.evict_overflow_commits();
    }

    pub fn clear_working_tree(&mut self) {
        self.working_tree.clear();
        self.working_tree.shrink_to_fit();
    }

    pub fn clear_all(&mut self) {
        self.clear_working_tree();
        self.commits.clear();
        self.commits.shrink_to_fit();
    }

    pub fn prune_expired(&mut self, now: Instant) -> usize {
        let before = self.working_tree.len() + self.commits.len();
        let ttl = self.ttl;
        self.working_tree.retain(|_, v| now.saturating_duration_since(v.inserted_at) < ttl);
        self.commits.retain(|_, v| now.saturating_duration_since(v.inserted_at) < ttl);
        if self.working_tree.is_empty() {
            self.working_tree.shrink_to_fit();
        }
        if self.commits.is_empty() {
            self.commits.shrink_to_fit();
        }
        before.saturating_sub(self.working_tree.len() + self.commits.len())
    }

    #[cfg(test)]
    pub fn working_tree_len(&self) -> usize {
        self.working_tree.len()
    }

    #[cfg(test)]
    pub fn commit_len(&self) -> usize {
        self.commits.len()
    }

    fn evict_overflow_working_tree(&mut self) {
        while self.working_tree.len() > self.max_entries {
            let Some(oldest) = self.working_tree.iter().min_by_key(|(_, v)| v.inserted_at).map(|(k, _)| k.clone())
            else {
                break;
            };
            self.working_tree.remove(&oldest);
        }
    }

    fn evict_overflow_commits(&mut self) {
        while self.commits.len() > self.max_entries {
            let Some(oldest) = self.commits.iter().min_by_key(|(_, v)| v.inserted_at).map(|(k, _)| k.clone())
            else {
                break;
            };
            self.commits.remove(&oldest);
        }
    }
}

pub fn neighbor_indices(len: usize, center: usize, radius: usize) -> Vec<usize> {
    if len <= 1 || center >= len || radius == 0 {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(radius * 2);
    for dist in 1..=radius {
        if center + dist < len {
            out.push(center + dist);
        }
        if center >= dist {
            out.push(center - dist);
        }
    }
    out
}

#[cfg(test)]
#[path = "../../../tests/app/unit/diff_cache.rs"]
mod tests;
