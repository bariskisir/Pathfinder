use chrono::{DateTime, Utc};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

const MAX_OUTPUT_LOG_ENTRIES: usize = 500;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitOutputEntry {
    pub id: u64,
    pub timestamp: DateTime<Utc>,
    pub repo_path: PathBuf,
    pub command_display: String,
    pub exit_code: Option<i32>,
    pub duration_ms: u64,
    pub stdout: String,
    pub stderr: String,
    pub success: bool,
}

/// Thread-safe ring buffer feeding the live Output console.
#[derive(Debug, Clone, Default)]
pub struct OutputLog {
    entries: Arc<RwLock<VecDeque<GitOutputEntry>>>,
    next_id: Arc<AtomicU64>,
}

impl OutputLog {
    pub fn new() -> Self {
        Self::default()
    }

    #[allow(clippy::too_many_arguments)]
    pub fn record(
        &self,
        repo_path: PathBuf,
        command_display: String,
        exit_code: Option<i32>,
        duration_ms: u64,
        stdout: String,
        stderr: String,
        success: bool,
    ) -> GitOutputEntry {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed) + 1;
        let entry = GitOutputEntry {
            id,
            timestamp: Utc::now(),
            repo_path,
            command_display,
            exit_code,
            duration_ms,
            stdout: truncate_log_text(stdout, 16_384),
            stderr: truncate_log_text(stderr, 16_384),
            success,
        };
        let mut guard = self.entries.write();
        if guard.len() >= MAX_OUTPUT_LOG_ENTRIES {
            guard.pop_front();
        }
        guard.push_back(entry.clone());
        entry
    }

    pub fn entries(&self) -> Vec<GitOutputEntry> {
        self.entries.read().iter().cloned().collect()
    }

    pub fn len(&self) -> usize {
        self.entries.read().len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.read().is_empty()
    }

    pub fn clear(&self) {
        self.entries.write().clear();
    }
}

fn truncate_log_text(s: String, max_bytes: usize) -> String {
    if s.len() <= max_bytes {
        return s;
    }
    let mut end = max_bytes;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}...\n[truncated]", &s[..end])
}
