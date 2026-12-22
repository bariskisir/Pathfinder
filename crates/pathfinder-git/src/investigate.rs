//! Focused history investigation (`git log -L`, `-S`, `-G`) with structured patches.

use crate::error::GitError;
use crate::error::GitResult;
use crate::repo::GitRepository;
use crate::runner::GitCommandSpec;
use serde::{Deserialize, Serialize};

const DEFAULT_MAX_COUNT: usize = 100;
const RECORD_SEP: char = '\x1e';
const FIELD_SEP: char = '\x1f';

/// Investigation query strategy passed to [`GitRepository::investigate`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum InvestigateMode {
    /// Track evolution of a line range (`git log -L <start>,<end>:<path>`).
    #[default]
    LineRange,
    /// Track evolution of a named function/symbol (`git log -L :<symbol>:<path>`).
    Symbol,
    /// Pickaxe search for commits changing occurrences of literal text (`git log -S`).
    Text,
    /// Pickaxe search for commits whose diff matches a regex (`git log -G`).
    Regex,
}

/// Parameters controlling a history investigation query.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InvestigateQuery {
    pub path: String,
    pub mode: InvestigateMode,
    pub start_line: Option<u32>,
    pub end_line: Option<u32>,
    pub symbol: String,
    pub search: String,
    pub max_count: usize,
}

impl Default for InvestigateQuery {
    fn default() -> Self {
        Self {
            path: String::new(),
            mode: InvestigateMode::LineRange,
            start_line: Some(1),
            end_line: Some(25),
            symbol: String::new(),
            search: String::new(),
            max_count: DEFAULT_MAX_COUNT,
        }
    }
}

/// Single commit match returned by [`GitRepository::investigate`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InvestigateEntry {
    pub hash: String,
    pub short_hash: String,
    pub author: String,
    pub author_timestamp: i64,
    pub date_iso: String,
    pub subject: String,
    pub patch: String,
}

/// Aggregated result of a history investigation query.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct InvestigateResult {
    pub path: String,
    pub entries: Vec<InvestigateEntry>,
}

pub(crate) fn parse_investigate_output(raw: &str) -> Vec<InvestigateEntry> {
    let mut entries = Vec::new();
    for record in raw.split(RECORD_SEP) {
        let trimmed = record.trim_start_matches(['\r', '\n']);
        if trimmed.is_empty() {
            continue;
        }
        let mut parts = trimmed.splitn(7, FIELD_SEP);
        let Some(hash) = parts.next() else {
            continue;
        };
        let Some(short_hash) = parts.next() else {
            continue;
        };
        let Some(author) = parts.next() else {
            continue;
        };
        let Some(ts_raw) = parts.next() else {
            continue;
        };
        let Some(date_iso) = parts.next() else {
            continue;
        };
        let Some(subject) = parts.next() else {
            continue;
        };
        let patch_raw = parts.next().unwrap_or_default();
        let hash = hash.trim().to_string();
        if hash.is_empty() {
            continue;
        }
        entries.push(InvestigateEntry {
            hash,
            short_hash: short_hash.trim().to_string(),
            author: author.trim().to_string(),
            author_timestamp: ts_raw.trim().parse::<i64>().unwrap_or(0),
            date_iso: date_iso.trim().to_string(),
            subject: subject.trim().to_string(),
            patch: patch_raw.trim_matches(['\r', '\n']).to_string(),
        });
    }
    entries
}

impl GitRepository {
    /// Runs a history investigation (`git log -L`, `-S`, or `-G`) over repository history.
    pub fn investigate(&self, query: &InvestigateQuery) -> GitResult<InvestigateResult> {
        let path = query.path.trim();
        let limit = if query.max_count == 0 {
            DEFAULT_MAX_COUNT
        } else {
            query.max_count.min(1000)
        };
        let format_arg = "--format=%x1e%H%x1f%h%x1f%an%x1f%at%x1f%aI%x1f%s%x1f".to_string();

        let mut args = vec![
            "--no-optional-locks".to_string(),
            "log".to_string(),
            format!("-n{limit}"),
            format_arg,
        ];

        match query.mode {
            InvestigateMode::LineRange => {
                if path.is_empty() {
                    return Err(GitError::InvalidInput(
                        "file path is required for line-range investigation".to_string(),
                    ));
                }
                let start = query.start_line.unwrap_or(1).max(1);
                let end = query.end_line.unwrap_or(start).max(start);
                args.push(format!("-L{start},{end}:{path}"));
            }
            InvestigateMode::Symbol => {
                if path.is_empty() {
                    return Err(GitError::InvalidInput(
                        "file path is required for symbol investigation".to_string(),
                    ));
                }
                let symbol = query.symbol.trim();
                if symbol.is_empty() {
                    return Err(GitError::InvalidInput(
                        "symbol name cannot be empty".to_string(),
                    ));
                }
                args.push(format!("-L:{symbol}:{path}"));
            }
            InvestigateMode::Text => {
                let search = query.search.trim();
                if search.is_empty() {
                    return Err(GitError::InvalidInput(
                        "search text cannot be empty".to_string(),
                    ));
                }
                args.push("-p".to_string());
                args.push("-S".to_string());
                args.push(search.to_string());
                if !path.is_empty() {
                    args.push("--".to_string());
                    args.push(path.to_string());
                }
            }
            InvestigateMode::Regex => {
                let search = query.search.trim();
                if search.is_empty() {
                    return Err(GitError::InvalidInput(
                        "search pattern cannot be empty".to_string(),
                    ));
                }
                args.push("-p".to_string());
                args.push("-G".to_string());
                args.push(search.to_string());
                if !path.is_empty() {
                    args.push("--".to_string());
                    args.push(path.to_string());
                }
            }
        }

        let out = self
            .runner
            .run(&GitCommandSpec::new(&self.root, args).silent())?;
        let entries = parse_investigate_output(&out.stdout_lossy());
        Ok(InvestigateResult {
            path: path.to_string(),
            entries,
        })
    }
}

#[cfg(test)]
#[path = "../tests/unit/investigate.rs"]
mod tests;
