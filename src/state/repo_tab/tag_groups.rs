use super::BranchListRow;
use super::branch_tree::TreeInput;
use crate::git::{GitRepository, TagInfo};
use regex::Regex;
use std::cmp::Ordering;
use std::collections::{BTreeMap, HashSet};

pub(in crate::state::repo_tab) fn compare_tags_newest_first(
    a_display: &str,
    a: &TagInfo,
    b_display: &str,
    b: &TagInfo,
) -> Ordering {
    b.creator_timestamp
        .cmp(&a.creator_timestamp)
        .then_with(|| b.tagger_date.cmp(&a.tagger_date))
        .then_with(|| a_display.to_lowercase().cmp(&b_display.to_lowercase()))
        .then_with(|| a_display.cmp(b_display))
        .then_with(|| a.name.cmp(&b.name))
}

#[derive(Default)]
pub(super) struct TagGroups(Vec<TagGroup>);

struct TagGroup {
    label: String,
    pattern: Regex,
}

pub(super) fn load_tags(repo: &GitRepository) -> (Vec<TagInfo>, TagGroups) {
    let tags = repo.list_tags().unwrap_or_default();
    if tags.is_empty() {
        return (tags, TagGroups::default());
    }
    let groups = repo
        .config_get("pathfinder.tagGrouping.groupPatterns")
        .ok()
        .flatten()
        .map_or_else(TagGroups::default, |value| TagGroups::parse(&value));
    (tags, groups)
}

impl TagGroups {
    fn parse(patterns: &str) -> Self {
        let mut expressions = Vec::new();
        let mut expression = String::new();
        let mut characters = patterns.chars();
        while let Some(ch) = characters.next() {
            match ch {
                ',' => expressions.push(std::mem::take(&mut expression)),
                '\\' => match characters.next() {
                    Some(',') => expression.push(','),
                    Some(escaped) => expression.extend(['\\', escaped]),
                    None => expression.push('\\'),
                },
                _ => expression.push(ch),
            }
        }
        expressions.push(expression);
        Self(
            expressions
                .iter()
                .map(|expression| expression.trim())
                .filter(|expression| !expression.is_empty())
                .filter_map(|expression| {
                    let (label, pattern) = expression
                        .split_once(':')
                        .filter(|(label, _)| {
                            !label.is_empty() && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                        })
                        .unwrap_or_else(|| {
                            (expression.strip_prefix("refs/tags/").unwrap_or(expression), expression)
                        });
                    Regex::new(&format!(r"\A(?:{pattern})\z"))
                        .ok()
                        .map(|pattern| TagGroup { label: label.into(), pattern })
                })
                .collect(),
        )
    }

    pub(super) fn append_rows<'a>(
        &self,
        items: Vec<TreeInput<&'a TagInfo>>,
        expanded_folders: &HashSet<String>,
        force_expand: bool,
        rows: &mut Vec<BranchListRow>,
    ) -> Vec<TreeInput<&'a TagInfo>> {
        if self.0.is_empty() {
            return items;
        }
        let mut groups: BTreeMap<usize, Vec<(String, &'a TagInfo)>> = BTreeMap::new();
        let mut ungrouped = Vec::new();
        for item in items {
            let matched = self.0.iter().enumerate().find_map(|(index, group)| {
                let captures = group.pattern.captures(&item.payload.full_ref)?;
                let display_name = captures
                    .name("name")
                    .filter(|name| !name.is_empty())
                    .map_or_else(|| item.path.clone(), |name| name.as_str().to_string());
                Some((index, display_name))
            });
            if let Some((index, display_name)) = matched {
                groups.entry(index).or_default().push((display_name, item.payload));
            } else {
                ungrouped.push(item);
            }
        }
        for (index, mut tags) in groups {
            let group = &self.0[index];
            let key = format!("tag-pattern:{index}:{}", group.label);
            let expanded = force_expand || expanded_folders.contains(&key);
            rows.push(BranchListRow::Folder { key, label: group.label.clone(), depth: 0, expanded });
            if expanded {
                tags.sort_by(|a, b| compare_tags_newest_first(&a.0, a.1, &b.0, b.1));
                rows.extend(tags.into_iter().map(|(display_name, tag)| BranchListRow::Tag {
                    name: tag.name.clone(),
                    display_name,
                    depth: 1,
                }));
            }
        }
        ungrouped
    }
}
