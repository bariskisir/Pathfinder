use super::types::FileStatusEntry;
use pathfinder_core::FileFilterSettings;
use std::collections::BTreeMap;

/// Hierarchical directory node powering the Directories pane.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectoryNode {
    pub name: String,
    /// Relative POSIX path (`""` for repository root).
    pub rel_path: String,
    pub changed_count: usize,
    pub staged_count: usize,
    pub conflict_count: usize,
    pub children: Vec<DirectoryNode>,
}

/// Builds the Directories tree from status entries and optional tracked file paths.
pub fn build_directory_tree(
    repo_name: &str,
    entries: &[FileStatusEntry],
    tracked_paths: &[String],
) -> DirectoryNode {
    #[derive(Default)]
    struct Builder {
        changed: usize,
        staged: usize,
        conflicts: usize,
        children: BTreeMap<String, Builder>,
    }

    fn insert_dir(
        node: &mut Builder,
        segments: &[&str],
        changed: bool,
        staged: bool,
        conflict: bool,
    ) {
        if changed {
            node.changed += 1;
        }
        if staged {
            node.staged += 1;
        }
        if conflict {
            node.conflicts += 1;
        }
        if let Some((first, rest)) = segments.split_first() {
            let child = node.children.entry((*first).to_string()).or_default();
            insert_dir(child, rest, changed, staged, conflict);
        }
    }

    fn finalize(name: String, rel_path: String, builder: Builder) -> DirectoryNode {
        let children = builder
            .children
            .into_iter()
            .map(|(child_name, child_builder)| {
                let child_path = if rel_path.is_empty() {
                    child_name.clone()
                } else {
                    format!("{rel_path}/{child_name}")
                };
                finalize(child_name, child_path, child_builder)
            })
            .collect();
        DirectoryNode {
            name,
            rel_path,
            changed_count: builder.changed,
            staged_count: builder.staged,
            conflict_count: builder.conflicts,
            children,
        }
    }

    let mut root = Builder::default();

    for path in tracked_paths {
        let parts: Vec<&str> = path.split('/').collect();
        if parts.len() > 1 {
            insert_dir(&mut root, &parts[..parts.len() - 1], false, false, false);
        }
    }

    for entry in entries {
        if entry.is_ignored() {
            continue;
        }
        let trimmed = entry.path.trim_end_matches('/');
        let parts: Vec<&str> = trimmed.split('/').collect();
        let dir_parts = if parts.len() > 1 {
            &parts[..parts.len() - 1]
        } else {
            &[]
        };
        let is_changed = !entry.is_unchanged();
        insert_dir(
            &mut root,
            dir_parts,
            is_changed,
            entry.is_staged(),
            entry.is_conflict,
        );
    }

    finalize(repo_name.to_string(), String::new(), root)
}

/// Filters Working Tree files according to the Directories selection,
/// toggle buttons (Unchanged/Ignored/Untracked/Recursive/Submodules), and search box.
pub fn filter_files<'a>(
    entries: &'a [FileStatusEntry],
    selected_dir: Option<&str>,
    filters: &FileFilterSettings,
    search_query: &str,
) -> Vec<&'a FileStatusEntry> {
    let query = search_query.trim().to_lowercase();
    let dir_prefix = selected_dir
        .map(|d| d.trim_matches('/'))
        .filter(|d| !d.is_empty());

    entries
        .iter()
        .filter(|e| {
            if e.is_unchanged() && !filters.show_unchanged {
                return false;
            }
            if e.is_ignored() && !filters.show_ignored {
                return false;
            }
            if e.is_untracked() && !filters.show_untracked {
                return false;
            }
            if e.is_assume_unchanged() && !filters.show_assume_unchanged {
                return false;
            }
            if e.is_skip_worktree() && !filters.show_skipped {
                return false;
            }
            if e.is_submodule && !filters.show_submodules {
                return false;
            }

            // Directory filter
            let file_dir = e.relative_dir();
            match (dir_prefix, filters.recursive_subdirectories) {
                (None, true) => {}
                (None, false) => {
                    if !file_dir.is_empty() {
                        return false;
                    }
                }
                (Some(dir), true) => {
                    if file_dir != dir && !file_dir.starts_with(&format!("{dir}/")) {
                        return false;
                    }
                }
                (Some(dir), false) => {
                    if file_dir != dir {
                        return false;
                    }
                }
            }

            query.is_empty() || e.path.to_lowercase().contains(&query)
        })
        .collect()
}
