use super::snapshots::{
    FilteredBranchesCache, FilteredBranchesCacheKey, FilteredFilesCache, FilteredFilesCacheKey,
};
use super::{
    BRANCH_ROW_HEIGHT, BranchListRow, BranchSectionKind, FILE_ROW_HEIGHT, FilteredBranchesResult,
    RepoTabState,
};
use crate::state::types::FileSortColumn;
use gpui_kit::{Pixels, Size, px, size};
use pathfinder_core::{Catalog, FileFilterSettings, FilenameMatchMode};
use pathfinder_git::{FileStatusEntry, filter_files};
use std::collections::BTreeMap;
use std::rc::Rc;

fn matches_file_query(
    entry: &FileStatusEntry,
    query: &str,
    use_regex: bool,
    match_mode: FilenameMatchMode,
    compiled_re: Option<&regex::Regex>,
) -> bool {
    if query.is_empty() {
        return true;
    }
    if use_regex {
        return compiled_re.is_some_and(|re| {
            re.is_match(&entry.path) || entry.orig_path.as_deref().is_some_and(|o| re.is_match(o))
        });
    }
    let case_sensitive = match match_mode {
        FilenameMatchMode::Exact => true,
        FilenameMatchMode::IgnoreCase => false,
        FilenameMatchMode::SmartUpperCase => query.chars().any(char::is_uppercase),
    };
    if case_sensitive {
        entry.path.contains(query)
            || entry
                .orig_path
                .as_deref()
                .is_some_and(|o| o.contains(query))
    } else {
        let q_lower = query.to_lowercase();
        entry.path.to_lowercase().contains(&q_lower)
            || entry
                .orig_path
                .as_deref()
                .is_some_and(|o| o.to_lowercase().contains(&q_lower))
    }
}

impl RepoTabState {
    /// Returns cached filtered + sorted file entries and matching virtual-list row sizes
    /// using default case-insensitive substring matching.
    pub fn get_filtered_files(
        &mut self,
        filters: &FileFilterSettings,
        search: &str,
    ) -> (Rc<Vec<FileStatusEntry>>, Rc<Vec<Size<Pixels>>>) {
        self.get_filtered_files_ext(filters, search, false, FilenameMatchMode::IgnoreCase)
    }

    /// Returns cached filtered + sorted file entries with optional regex matching and
    /// configurable filename case sensitivity (`FilenameMatchMode`), recomputing ONLY
    /// when inputs change.
    pub fn get_filtered_files_ext(
        &mut self,
        filters: &FileFilterSettings,
        search: &str,
        use_regex: bool,
        match_mode: FilenameMatchMode,
    ) -> (Rc<Vec<FileStatusEntry>>, Rc<Vec<Size<Pixels>>>) {
        let key = FilteredFilesCacheKey {
            status_revision: self.status_revision,
            selected_dir: self.selected_dir.clone(),
            filters: filters.clone(),
            search: search.to_string(),
            use_regex,
            match_mode,
            sort_col: self.file_sort,
            sort_asc: self.file_sort_asc,
        };

        if let Some(cache) = &self.filtered_files_cache
            && cache.key == key
        {
            return (cache.files.clone(), cache.row_sizes.clone());
        }

        // Apply structural status/directory filters via pathfinder-git, then apply
        // regex / case-mode query matching locally.
        let trimmed = search.trim();
        let compiled_re = if use_regex && !trimmed.is_empty() {
            let case_insensitive = match match_mode {
                FilenameMatchMode::Exact => false,
                FilenameMatchMode::IgnoreCase => true,
                FilenameMatchMode::SmartUpperCase => !trimmed.chars().any(char::is_uppercase),
            };
            regex::RegexBuilder::new(trimmed)
                .case_insensitive(case_insensitive)
                .build()
                .ok()
        } else {
            None
        };

        let mut list: Vec<FileStatusEntry> = filter_files(
            &self.status.entries,
            self.selected_dir.as_deref(),
            filters,
            "",
        )
        .into_iter()
        .filter(|e| matches_file_query(e, trimmed, use_regex, match_mode, compiled_re.as_ref()))
        .cloned()
        .collect();

        let sort_col = self.file_sort;
        let sort_asc = self.file_sort_asc;
        let separate = filters.separate_working_tree_and_index;
        list.sort_by(|a, b| {
            let group_ord = if separate {
                let rank = |e: &FileStatusEntry| -> u8 {
                    if e.is_conflict {
                        0
                    } else if e.is_staged() {
                        1
                    } else if e.is_unstaged() || e.is_untracked() {
                        2
                    } else {
                        3
                    }
                };
                rank(a).cmp(&rank(b))
            } else {
                std::cmp::Ordering::Equal
            };
            group_ord.then_with(|| {
                let ord = match sort_col {
                    FileSortColumn::Name => a
                        .file_name()
                        .to_lowercase()
                        .cmp(&b.file_name().to_lowercase())
                        .then_with(|| a.file_name().cmp(b.file_name())),
                    FileSortColumn::Directory => a
                        .relative_dir()
                        .to_lowercase()
                        .cmp(&b.relative_dir().to_lowercase())
                        .then_with(|| {
                            a.file_name()
                                .to_lowercase()
                                .cmp(&b.file_name().to_lowercase())
                        }),
                    FileSortColumn::State => a
                        .primary_change_kind()
                        .label()
                        .cmp(b.primary_change_kind().label())
                        .then_with(|| a.path.cmp(&b.path)),
                };
                if sort_asc { ord } else { ord.reverse() }
            })
        });

        let row_sizes = Rc::new(vec![size(px(0.0), px(FILE_ROW_HEIGHT)); list.len()]);
        let files = Rc::new(list);
        self.filtered_files_cache = Some(FilteredFilesCache {
            key,
            files: files.clone(),
            row_sizes: row_sizes.clone(),
        });
        (files, row_sizes)
    }

    /// Toggles expand/collapse state for a Branches tree section (`Local Branches`, remote, or `Tags`).
    pub fn toggle_branch_section(&mut self, kind: &BranchSectionKind) {
        match kind {
            BranchSectionKind::Local => {
                self.branches_local_expanded = !self.branches_local_expanded;
            }
            BranchSectionKind::Remote(name) => {
                if !self.branches_collapsed_remotes.remove(name) {
                    self.branches_collapsed_remotes.insert(name.clone());
                }
            }
            BranchSectionKind::Tags => {
                self.branches_tags_expanded = !self.branches_tags_expanded;
            }
        }
        self.filtered_branches_cache = None;
    }

    /// Returns cached collapsible Branches & Tags tree rows in O(1) per frame,
    /// grouped into `Local Branches`, each configured remote (`origin - <url>`), and `Tags`.
    pub fn get_filtered_branches(
        &mut self,
        filter_lower: &str,
        include_head: bool,
        cat: &Catalog,
    ) -> FilteredBranchesResult {
        let mut collapsed_remotes: Vec<String> =
            self.branches_collapsed_remotes.iter().cloned().collect();
        collapsed_remotes.sort();

        let key = FilteredBranchesCacheKey {
            branches_revision: self.branches_revision,
            include_head,
            local_expanded: self.branches_local_expanded,
            tags_expanded: self.branches_tags_expanded,
            collapsed_remotes,
            filter: filter_lower.to_string(),
            locale_code: cat.active_code().to_string(),
        };

        if let Some(cache) = &self.filtered_branches_cache
            && cache.key == key
        {
            return (cache.rows.clone(), cache.row_sizes.clone(), cache.counts);
        }

        let force_expand = !filter_lower.is_empty();
        let mut local = Vec::new();
        let mut remote_groups: BTreeMap<String, Vec<BranchListRow>> = BTreeMap::new();
        for remote in &self.remotes {
            remote_groups.entry(remote.name.clone()).or_default();
        }
        let mut remote_total = 0usize;

        for b in self.branches.iter() {
            if !filter_lower.is_empty() && !b.name.to_lowercase().contains(filter_lower) {
                continue;
            }
            if b.is_remote {
                remote_total += 1;
                let (rname, short) = b
                    .name
                    .split_once('/')
                    .map(|(r, s)| (r.to_string(), s.to_string()))
                    .unwrap_or_else(|| ("origin".to_string(), b.name.clone()));
                remote_groups
                    .entry(rname)
                    .or_default()
                    .push(BranchListRow::RemoteBranch {
                        name: b.name.clone(),
                        short_name: short,
                    });
            } else {
                local.push(BranchListRow::LocalBranch {
                    name: b.name.clone(),
                    is_current: b.is_current,
                    upstream: b.upstream.clone(),
                    ahead: b.ahead,
                    behind: b.behind,
                });
            }
        }
        // Keep current branch pinned first among local branches
        local.sort_by(|a, b| {
            let a_cur = matches!(
                a,
                BranchListRow::LocalBranch {
                    is_current: true,
                    ..
                }
            );
            let b_cur = matches!(
                b,
                BranchListRow::LocalBranch {
                    is_current: true,
                    ..
                }
            );
            b_cur.cmp(&a_cur)
        });

        let mut tags = Vec::new();
        for tag in self.tags.iter() {
            if !filter_lower.is_empty() && !tag.name.to_lowercase().contains(filter_lower) {
                continue;
            }
            tags.push(BranchListRow::Tag {
                name: tag.name.clone(),
            });
        }

        let counts = (local.len(), remote_total, tags.len());
        let mut rows = Vec::with_capacity(local.len() + remote_total + tags.len() + 6);

        if include_head {
            let head_short = self
                .status
                .branch
                .oid
                .as_deref()
                .map(|h| pathfinder_core::truncate_chars(h, 8).to_string())
                .unwrap_or_else(|| "HEAD".to_string());
            rows.push(BranchListRow::Head {
                short_hash: head_short,
            });
        }

        let local_expanded = self.branches_local_expanded || force_expand;
        rows.push(BranchListRow::SectionHeader {
            kind: BranchSectionKind::Local,
            label: cat.t("branches.local_branches").to_string(),
            subtitle: None,
            count: local.len(),
            expanded: local_expanded,
        });
        if local_expanded {
            rows.extend(local);
        }

        for (rname, rbranches) in remote_groups {
            if rbranches.is_empty() && !filter_lower.is_empty() {
                continue;
            }
            let r_expanded = !self.branches_collapsed_remotes.contains(&rname) || force_expand;
            let url = self
                .remotes
                .iter()
                .find(|r| r.name == rname)
                .map(|r| r.fetch_url.clone())
                .filter(|u| !u.is_empty());
            rows.push(BranchListRow::SectionHeader {
                kind: BranchSectionKind::Remote(rname.clone()),
                label: rname,
                subtitle: url,
                count: rbranches.len(),
                expanded: r_expanded,
            });
            if r_expanded {
                rows.extend(rbranches);
            }
        }

        let tags_expanded = self.branches_tags_expanded || (force_expand && !tags.is_empty());
        rows.push(BranchListRow::SectionHeader {
            kind: BranchSectionKind::Tags,
            label: cat.t("branches.tab_tags").to_string(),
            subtitle: None,
            count: tags.len(),
            expanded: tags_expanded,
        });
        if tags_expanded {
            rows.extend(tags);
        }

        let row_sizes = Rc::new(vec![size(px(0.0), px(BRANCH_ROW_HEIGHT)); rows.len()]);
        let rows_rc = Rc::new(rows);
        self.filtered_branches_cache = Some(FilteredBranchesCache {
            key,
            rows: rows_rc.clone(),
            row_sizes: row_sizes.clone(),
            counts,
        });
        (rows_rc, row_sizes, counts)
    }
}
