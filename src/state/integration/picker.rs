use super::Integration;
use crate::git::GraphRow;
use regex::RegexBuilder;
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RevisionPicker {
    pub operation: Integration,
    pub regex: bool,
    pub branches_only: bool,
    pub loading: bool,
    pub has_more: bool,
    pub error: Option<String>,
    pub invalid_pattern: bool,
    additional: std::collections::BTreeSet<usize>,
    pub selection: Option<usize>,
    pub visible: Arc<Vec<usize>>,
    pub(super) rows: Arc<Vec<GraphRow>>,
    pub(super) root: PathBuf,
    pub(super) head: Option<String>,
    pub(super) requested: String,
    pub(super) limit: usize,
    pub(super) request: Arc<()>,
}

impl RevisionPicker {
    pub(super) fn new(operation: Integration, root: PathBuf, head: Option<String>, target: &str) -> Self {
        Self {
            operation,
            root,
            head,
            requested: target.to_owned(),
            regex: false,
            branches_only: false,
            loading: true,
            has_more: false,
            error: None,
            invalid_pattern: false,
            additional: Default::default(),
            selection: None,
            visible: Arc::default(),
            rows: Arc::default(),
            limit: super::history::PAGE_SIZE,
            request: Arc::new(()),
        }
    }

    pub fn row(&self, index: usize) -> Option<&GraphRow> {
        self.rows.get(*self.visible.get(index)?)
    }

    pub fn selected(&self) -> Option<&str> {
        Some(&self.row(self.selection?)?.commit.hash)
    }

    pub fn is_selected(&self, index: usize) -> bool {
        self.selection == Some(index) || self.additional.contains(&index)
    }

    pub(super) fn select(&mut self, index: usize, extend: bool, toggle: bool) {
        if matches!(self.operation, Integration::CherryPick | Integration::Revert)
            && let Some(anchor) = self.selection
        {
            if extend {
                if !toggle {
                    self.additional.clear();
                }
                self.additional.extend(anchor.min(index)..=anchor.max(index));
                self.additional.remove(&anchor);
                return;
            }
            if toggle {
                if index == anchor {
                    self.selection = self.additional.pop_first();
                } else if !self.additional.remove(&index) {
                    self.additional.insert(index);
                }
                return;
            }
        }
        self.additional.clear();
        self.selection = Some(index);
    }

    pub(super) fn selected_hashes(&self) -> Vec<String> {
        let mut hashes: Vec<_> = (0..self.visible.len())
            .filter(|&i| self.is_selected(i))
            .filter_map(|i| self.row(i).map(|r| r.commit.hash.clone()))
            .collect();
        if self.operation == Integration::CherryPick {
            hashes.reverse();
        }
        hashes
    }

    pub fn can_submit(&self) -> bool {
        !self.loading
            && self.error.is_none()
            && self.selected().is_some_and(|hash| {
                self.operation != Integration::Rebase
                    || (self.head.is_some() && self.head.as_deref() != Some(hash))
            })
    }

    pub(super) fn filter(&mut self, query: &str) {
        self.additional.clear();
        let selected = self.selected().map(str::to_owned);
        let pattern = if self.regex { query.to_string() } else { regex::escape(query) };
        let matcher = RegexBuilder::new(&pattern).case_insensitive(true).build();
        self.invalid_pattern = matcher.is_err();
        let mut visible = Vec::new();
        let mut selection = None;
        if let Ok(matcher) = matcher {
            for (idx, row) in self.rows.iter().enumerate() {
                let c = &row.commit;
                if !(query.is_empty()
                    || [&c.hash, &c.subject, &c.author_name, &c.author_email].iter().any(|v| matcher.is_match(v))
                    || c.refs.iter().any(|r| matcher.is_match(&r.name)))
                {
                    continue;
                }
                if selected.as_ref() == Some(&c.hash) {
                    selection = Some(visible.len());
                }
                visible.push(idx);
            }
        }
        self.selection = selection.or_else(|| (!visible.is_empty()).then_some(0));
        self.visible = Arc::new(visible);
    }

    pub(super) fn replace_rows(&mut self, rows: Vec<GraphRow>) {
        let target = self.selected().map(str::to_owned).or_else(|| self.head.clone());
        self.selection = rows.iter().position(|row| {
            let commit = &row.commit;
            if self.requested.is_empty() {
                target.as_ref() == Some(&commit.hash)
            } else {
                commit.hash == self.requested || commit.refs.iter().any(|r| r.name == self.requested)
            }
        });
        self.requested.clear();
        self.visible = Arc::new((0..rows.len()).collect());
        self.rows = Arc::new(rows);
    }
}
