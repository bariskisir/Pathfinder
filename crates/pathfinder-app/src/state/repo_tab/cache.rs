use super::snapshots::{
    FilteredBranchesCache, FilteredBranchesCacheKey, FilteredFilesCache, FilteredFilesCacheKey,
};
use super::{
    BRANCH_ROW_HEIGHT, BranchListRow, FILE_ROW_HEIGHT, FilteredBranchesResult, RepoTabState,
};
use crate::state::types::{BranchesTab, FileSortColumn};
use gpui_kit::{Pixels, Size, px, size};
use pathfinder_core::{Catalog, FileFilterSettings};
use pathfinder_git::{FileStatusEntry, filter_files};
use std::rc::Rc;

impl RepoTabState {
    /// Returns cached filtered + sorted file entries and matching virtual-list row sizes,
    /// recomputing ONLY when status, directory filter, filter toggles, search query, or sort changes.
    pub fn get_filtered_files(
        &mut self,
        filters: &FileFilterSettings,
        search: &str,
    ) -> (Rc<Vec<FileStatusEntry>>, Rc<Vec<Size<Pixels>>>) {
        let key = FilteredFilesCacheKey {
            status_revision: self.status_revision,
            selected_dir: self.selected_dir.clone(),
            filters: filters.clone(),
            search: search.to_string(),
            sort_col: self.file_sort,
            sort_asc: self.file_sort_asc,
        };

        if let Some(cache) = &self.filtered_files_cache
            && cache.key == key
        {
            return (cache.files.clone(), cache.row_sizes.clone());
        }

        let mut list: Vec<FileStatusEntry> = filter_files(
            &self.status.entries,
            self.selected_dir.as_deref(),
            filters,
            search,
        )
        .into_iter()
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
                    FileSortColumn::Name => a.file_name().cmp(b.file_name()),
                    FileSortColumn::Directory => a
                        .path
                        .to_lowercase()
                        .cmp(&b.path.to_lowercase())
                        .then_with(|| a.path.cmp(&b.path)),
                    FileSortColumn::State => a
                        .primary_change_kind()
                        .short_badge()
                        .cmp(b.primary_change_kind().short_badge())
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

    /// Returns cached filtered Branches & Tags rows for the active `BranchesTab` in O(1) per frame,
    /// along with `(local_count, remote_count, tags_count)` for the tab strip.
    pub fn get_filtered_branches(
        &mut self,
        filter_lower: &str,
        cat: &Catalog,
    ) -> FilteredBranchesResult {
        let key = FilteredBranchesCacheKey {
            branches_revision: self.branches_revision,
            active_tab: self.branches_tab,
            filter: filter_lower.to_string(),
            locale_code: cat.active_code().to_string(),
        };

        if let Some(cache) = &self.filtered_branches_cache
            && cache.key == key
        {
            return (cache.rows.clone(), cache.row_sizes.clone(), cache.counts);
        }

        let mut local = Vec::new();
        let mut remote = Vec::new();
        for b in self.branches.iter() {
            if !filter_lower.is_empty() && !b.name.to_lowercase().contains(filter_lower) {
                continue;
            }
            if b.is_remote {
                remote.push(BranchListRow::RemoteBranch {
                    name: b.name.clone(),
                });
            } else {
                local.push(BranchListRow::LocalBranch {
                    name: b.name.clone(),
                    is_current: b.is_current,
                    ahead: b.ahead,
                    behind: b.behind,
                });
            }
        }
        let mut tags = Vec::new();
        for tag in self.tags.iter() {
            if !filter_lower.is_empty() && !tag.name.to_lowercase().contains(filter_lower) {
                continue;
            }
            tags.push(BranchListRow::Tag {
                name: tag.name.clone(),
            });
        }

        let counts = (local.len(), remote.len(), tags.len());
        let rows = match self.branches_tab {
            BranchesTab::Local => local,
            BranchesTab::Remote => remote,
            BranchesTab::Tags => tags,
        };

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
