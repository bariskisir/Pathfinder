use super::*;
use pretty_assertions::assert_eq;

fn leaf_names(rows: &[BranchListRow]) -> Vec<String> {
    rows.iter()
        .map(|r| match r {
            BranchListRow::Folder {
                label,
                depth,
                expanded,
                ..
            } => format!(
                "{}{} {label}/",
                "  ".repeat(*depth),
                if *expanded { "v" } else { ">" }
            ),
            BranchListRow::LocalBranch {
                display_name,
                depth,
                is_current,
                ..
            } => format!(
                "{}{}{display_name}",
                "  ".repeat(*depth),
                if *is_current { "*" } else { "" }
            ),
            BranchListRow::RemoteBranch {
                display_name,
                depth,
                ..
            } => format!("{}{display_name}", "  ".repeat(*depth)),
            BranchListRow::Tag {
                display_name,
                depth,
                ..
            } => format!("{}{display_name}", "  ".repeat(*depth)),
            other => format!("{other:?}"),
        })
        .collect()
}

#[test]
fn groups_slash_prefixes_only_when_at_least_two_siblings_exist() {
    let inputs = vec![
        TreeInput {
            path: "feature/themes".into(),
            payload: ("feature/themes".to_string(), false),
        },
        TreeInput {
            path: "feature/argon_theme".into(),
            payload: ("feature/argon_theme".to_string(), false),
        },
        TreeInput {
            path: "hotfix/solo".into(),
            payload: ("hotfix/solo".to_string(), false),
        },
        TreeInput {
            path: "master".into(),
            payload: ("master".to_string(), true),
        },
    ];
    let mut rows = Vec::new();
    append_slash_tree_rows(
        "local",
        inputs,
        &HashSet::new(),
        false,
        &mut rows,
        &|leaves| {
            leaves.sort_by(|a, b| {
                b.1.1
                    .cmp(&a.1.1)
                    .then_with(|| a.0.to_lowercase().cmp(&b.0.to_lowercase()))
            });
        },
        &|display_name, depth, (name, is_current)| BranchListRow::LocalBranch {
            name,
            display_name,
            depth,
            is_current,
            upstream: None,
            ahead: 0,
            behind: 0,
        },
    );

    assert_eq!(
        leaf_names(&rows),
        vec![
            "v feature/",
            "  argon_theme",
            "  themes",
            "*master",
            "hotfix/solo",
        ]
    );
}

#[test]
fn nested_folders_and_collapse_state_work_for_tags_and_remotes() {
    let inputs = vec![
        TreeInput {
            path: "release/v1/alpha".into(),
            payload: "release/v1/alpha".to_string(),
        },
        TreeInput {
            path: "release/v1/beta".into(),
            payload: "release/v1/beta".to_string(),
        },
        TreeInput {
            path: "release/v2/only".into(),
            payload: "release/v2/only".to_string(),
        },
        TreeInput {
            path: "v0.5.0".into(),
            payload: "v0.5.0".to_string(),
        },
    ];
    let mut rows = Vec::new();
    append_slash_tree_rows(
        "tags",
        inputs,
        &HashSet::new(),
        false,
        &mut rows,
        &|leaves| leaves.sort_by_key(|a| a.0.to_lowercase()),
        &|display_name, depth, name| BranchListRow::Tag {
            name,
            display_name,
            depth,
        },
    );
    assert_eq!(
        leaf_names(&rows),
        vec![
            "v release/",
            "  v v1/",
            "    alpha",
            "    beta",
            "  v2/only",
            "v0.5.0",
        ]
    );

    // Collapsing `tags:release` hides its nested children cleanly.
    let mut collapsed = HashSet::new();
    collapsed.insert("tags:release".to_string());
    let mut collapsed_rows = Vec::new();
    let inputs2 = vec![
        TreeInput {
            path: "release/v1/alpha".into(),
            payload: "release/v1/alpha".to_string(),
        },
        TreeInput {
            path: "release/v1/beta".into(),
            payload: "release/v1/beta".to_string(),
        },
        TreeInput {
            path: "v0.5.0".into(),
            payload: "v0.5.0".to_string(),
        },
    ];
    append_slash_tree_rows(
        "tags",
        inputs2,
        &collapsed,
        false,
        &mut collapsed_rows,
        &|leaves| leaves.sort_by_key(|a| a.0.to_lowercase()),
        &|display_name, depth, name| BranchListRow::Tag {
            name,
            display_name,
            depth,
        },
    );
    assert_eq!(leaf_names(&collapsed_rows), vec!["> release/", "v0.5.0"]);
}
