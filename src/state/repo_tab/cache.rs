use super::branch_tree::{TreeInput, append_slash_tree_rows};
use super::snapshots::{
    FilteredBranchesCache, FilteredBranchesCacheKey, FilteredFilesCache, FilteredFilesCacheKey,
};
use super::{
    BRANCH_ROW_HEIGHT, BranchListRow, BranchSectionKind, FILE_ROW_HEIGHT, FilteredBranchesResult, RepoTabState,
};
use crate::foundation::{Catalog, ChangesScope, FileFilterSettings, FilenameMatchMode};
use crate::git::{FileChangeKind, FileStatusEntry, filter_files};
use crate::state::types::{FileSortColumn, FilesStatusFilter};
use gpui_kit::{Pixels, Size, px, size};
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
        entry.path.contains(query) || entry.orig_path.as_deref().is_some_and(|o| o.contains(query))
    } else {
        let q_lower = query.to_lowercase();
        entry.path.to_lowercase().contains(&q_lower)
            || entry.orig_path.as_deref().is_some_and(|o| o.to_lowercase().contains(&q_lower))
    }
}

impl RepoTabState {
    pub fn get_filtered_files(
        &mut self,
        filters: &FileFilterSettings,
        search: &str,
    ) -> (Rc<Vec<FileStatusEntry>>, Rc<Vec<Size<Pixels>>>) {
        self.get_filtered_files_ext(filters, search, false, FilenameMatchMode::IgnoreCase)
    }

    pub fn get_filtered_files_ext(
        &mut self,
        filters: &FileFilterSettings,
        search: &str,
        use_regex: bool,
        match_mode: FilenameMatchMode,
    ) -> (Rc<Vec<FileStatusEntry>>, Rc<Vec<Size<Pixels>>>) {
        self.get_filtered_files_scoped(
            filters,
            ChangesScope::AllChanges,
            false,
            FilesStatusFilter::All,
            search,
            use_regex,
            match_mode,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn get_filtered_files_scoped(
        &mut self,
        filters: &FileFilterSettings,
        changes_scope: ChangesScope,
        group_directories: bool,
        status_filter: FilesStatusFilter,
        search: &str,
        use_regex: bool,
        match_mode: FilenameMatchMode,
    ) -> (Rc<Vec<FileStatusEntry>>, Rc<Vec<Size<Pixels>>>) {
        let key = FilteredFilesCacheKey {
            status_revision: self.status_revision,
            selected_dir: self.selected_dir.clone(),
            filters: filters.clone(),
            changes_scope,
            group_directories,
            status_filter,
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

        let trimmed = search.trim();
        let compiled_re = if use_regex && !trimmed.is_empty() {
            let case_insensitive = match match_mode {
                FilenameMatchMode::Exact => false,
                FilenameMatchMode::IgnoreCase => true,
                FilenameMatchMode::SmartUpperCase => !trimmed.chars().any(char::is_uppercase),
            };
            regex::RegexBuilder::new(trimmed).case_insensitive(case_insensitive).build().ok()
        } else {
            None
        };

        let mut list: Vec<FileStatusEntry> =
            filter_files(&self.status.entries, self.selected_dir.as_deref(), filters, "")
                .into_iter()
                .filter(|e| match changes_scope {
                    ChangesScope::AllChanges => true,
                    ChangesScope::WorkingTreeOnly => e.is_unstaged() || e.is_untracked() || e.is_conflict,
                    ChangesScope::StagedOnly => e.is_staged() || e.is_conflict,
                })
                .filter(|e| match status_filter {
                    FilesStatusFilter::All => true,
                    FilesStatusFilter::Modified => matches!(
                        e.primary_change_kind(),
                        FileChangeKind::Modified | FileChangeKind::TypeChanged | FileChangeKind::Renamed
                    ),
                    FilesStatusFilter::Added => matches!(
                        e.primary_change_kind(),
                        FileChangeKind::Added | FileChangeKind::Untracked | FileChangeKind::Copied
                    ),
                    FilesStatusFilter::Deleted => {
                        matches!(e.primary_change_kind(), FileChangeKind::Deleted)
                    }
                    FilesStatusFilter::Conflicted => e.is_conflict,
                })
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
            let dir_ord = if group_directories {
                a.relative_dir().to_lowercase().cmp(&b.relative_dir().to_lowercase())
            } else {
                std::cmp::Ordering::Equal
            };
            group_ord.then(dir_ord).then_with(|| {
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
                        .then_with(|| a.file_name().to_lowercase().cmp(&b.file_name().to_lowercase())),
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
        self.filtered_files_cache =
            Some(FilteredFilesCache { key, files: files.clone(), row_sizes: row_sizes.clone() });
        (files, row_sizes)
    }
}

#[path = "branch_filter.rs"]
mod branch_filter;
