use super::BranchListRow;
use std::collections::{BTreeMap, HashSet};

const MIN_SIBLINGS_FOR_FOLDER: usize = 2;

#[derive(Clone)]
pub(super) struct TreeInput<T> {
    pub path: String,
    pub payload: T,
}

pub(super) fn append_slash_tree_rows<T>(
    section_prefix: &str,
    items: Vec<TreeInput<T>>,
    expanded_folders: &HashSet<String>,
    force_expand: bool,
    out: &mut Vec<BranchListRow>,
    sort_leaves: &impl Fn(&mut Vec<(String, T)>),
    to_leaf_row: &impl Fn(String, usize, T) -> BranchListRow,
) {
    build_level(section_prefix, "", 0, items, expanded_folders, force_expand, out, sort_leaves, to_leaf_row);
}

#[allow(clippy::too_many_arguments)]
fn build_level<T>(
    section_prefix: &str,
    folder_path: &str,
    depth: usize,
    items: Vec<TreeInput<T>>,
    expanded_folders: &HashSet<String>,
    force_expand: bool,
    out: &mut Vec<BranchListRow>,
    sort_leaves: &impl Fn(&mut Vec<(String, T)>),
    to_leaf_row: &impl Fn(String, usize, T) -> BranchListRow,
) {
    let mut groups: BTreeMap<String, Vec<TreeInput<T>>> = BTreeMap::new();
    let mut leaves: Vec<(String, T)> = Vec::new();

    for item in items {
        if let Some((seg, rest)) = item.path.split_once('/')
            && !seg.is_empty()
            && !rest.is_empty()
        {
            groups
                .entry(seg.to_string())
                .or_default()
                .push(TreeInput { path: rest.to_string(), payload: item.payload });
        } else {
            leaves.push((item.path, item.payload));
        }
    }

    let mut folders: Vec<(String, Vec<TreeInput<T>>)> = Vec::new();
    for (seg, mut children) in groups {
        if children.len() >= MIN_SIBLINGS_FOR_FOLDER {
            folders.push((seg, children));
        } else if let Some(only) = children.pop() {
            leaves.push((format!("{seg}/{}", only.path), only.payload));
        }
    }

    folders.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()).then_with(|| a.0.cmp(&b.0)));

    for (seg, children) in folders {
        let next_folder_path = if folder_path.is_empty() { seg.clone() } else { format!("{folder_path}/{seg}") };
        let key = format!("{section_prefix}:{next_folder_path}");
        let expanded = force_expand || expanded_folders.contains(&key);
        out.push(BranchListRow::Folder { key, label: seg, depth, expanded });
        if expanded {
            build_level(
                section_prefix,
                &next_folder_path,
                depth + 1,
                children,
                expanded_folders,
                force_expand,
                out,
                sort_leaves,
                to_leaf_row,
            );
        }
    }

    sort_leaves(&mut leaves);
    for (display_name, payload) in leaves {
        out.push(to_leaf_row(display_name, depth, payload));
    }
}

#[cfg(test)]
#[path = "../../../tests/app/unit/branch_tree.rs"]
mod tests;
