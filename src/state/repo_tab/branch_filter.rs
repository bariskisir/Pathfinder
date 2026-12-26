use super::*;

impl RepoTabState {
    pub fn toggle_branch_section(&mut self, kind: &BranchSectionKind) {
        match kind {
            BranchSectionKind::Worktrees => self.worktrees_expanded = !self.worktrees_expanded,
            BranchSectionKind::Local => {
                self.branches_local_expanded = !self.branches_local_expanded;
            }
            BranchSectionKind::Remote(name) => {
                if !self.branches_expanded_remotes.remove(name) {
                    self.branches_expanded_remotes.insert(name.clone());
                }
            }
            BranchSectionKind::Tags => {
                self.branches_tags_expanded = !self.branches_tags_expanded;
            }
        }
        self.filtered_branches_cache = None;
    }

    pub fn toggle_branch_folder(&mut self, key: &str) {
        if !self.branches_expanded_folders.remove(key) {
            self.branches_expanded_folders.insert(key.to_string());
        }
        self.filtered_branches_cache = None;
    }

    pub fn get_filtered_branches(
        &mut self,
        filter_lower: &str,
        include_head: bool,
        cat: &Catalog,
    ) -> FilteredBranchesResult {
        let mut expanded_remotes: Vec<String> = self.branches_expanded_remotes.iter().cloned().collect();
        expanded_remotes.sort();
        let mut expanded_folders: Vec<String> = self.branches_expanded_folders.iter().cloned().collect();
        expanded_folders.sort();

        let key = FilteredBranchesCacheKey {
            branches_revision: self.branches_revision,
            include_head,
            local_expanded: self.branches_local_expanded,
            tags_expanded: self.branches_tags_expanded,
            expanded_remotes,
            expanded_folders,
            filter: filter_lower.to_string(),
            locale_code: cat.active_code().to_string(),
        };

        if let Some(cache) = &self.filtered_branches_cache
            && cache.key == key
        {
            return (cache.rows.clone(), cache.row_sizes.clone(), cache.counts);
        }

        let force_expand = !filter_lower.is_empty();
        let mut local_items = Vec::new();
        let mut remote_groups: BTreeMap<String, Vec<TreeInput<String>>> = BTreeMap::new();
        for remote in &self.remotes {
            remote_groups.entry(remote.name.clone()).or_default();
        }
        let mut remote_total = 0usize;

        let linked = crate::state::linked_worktrees(&self.worktrees)
            .filter_map(|tree| tree.branch.as_deref())
            .collect::<std::collections::HashSet<_>>();
        for b in self.branches.iter() {
            if !b.is_remote && linked.contains(b.name.as_str()) {
                continue;
            }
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
                remote_groups.entry(rname).or_default().push(TreeInput { path: short, payload: b.name.clone() });
            } else {
                local_items.push(TreeInput {
                    path: b.name.clone(),
                    payload: (b.name.clone(), b.is_current, b.upstream.clone(), b.ahead, b.behind),
                });
            }
        }

        let mut tag_items = Vec::new();
        for tag in self.tags.iter() {
            if !filter_lower.is_empty() && !tag.name.to_lowercase().contains(filter_lower) {
                continue;
            }
            tag_items.push(TreeInput { path: tag.name.clone(), payload: tag });
        }

        let local_count = local_items.len();
        let tags_count = tag_items.len();
        let counts = (local_count, remote_total, tags_count);
        let mut rows = Vec::with_capacity(local_count + remote_total + tags_count + 8);

        if include_head {
            let head_short = self
                .status
                .branch
                .oid
                .as_deref()
                .map(|h| crate::foundation::truncate_chars(h, 8).to_string())
                .unwrap_or_else(|| "HEAD".to_string());
            rows.push(BranchListRow::Head { short_hash: head_short });
        }

        let local_expanded = self.branches_local_expanded || force_expand;
        rows.push(BranchListRow::SectionHeader {
            kind: BranchSectionKind::Local,
            label: cat.t("branches.local_branches").to_string(),
            subtitle: None,
            count: local_count,
            expanded: local_expanded,
        });
        if local_expanded {
            append_slash_tree_rows(
                "local",
                local_items,
                &self.branches_expanded_folders,
                force_expand,
                &mut rows,
                &|leaves| {
                    leaves.sort_by(|a, b| {
                        b.1.1
                            .cmp(&a.1.1)
                            .then_with(|| a.0.to_lowercase().cmp(&b.0.to_lowercase()))
                            .then_with(|| a.0.cmp(&b.0))
                    });
                },
                &|display_name, depth, (name, is_current, upstream, ahead, behind)| BranchListRow::LocalBranch {
                    name,
                    display_name,
                    depth,
                    is_current,
                    upstream,
                    ahead,
                    behind,
                },
            );
        }

        if include_head {
            self.append_worktree_rows(&mut rows, filter_lower, cat);
        }
        for (rname, rbranches) in remote_groups {
            if rbranches.is_empty() && !filter_lower.is_empty() {
                continue;
            }
            let r_expanded = self.branches_expanded_remotes.contains(&rname) || force_expand;
            let url = self
                .remotes
                .iter()
                .find(|r| r.name == rname)
                .map(|r| r.fetch_url.clone())
                .filter(|u| !u.is_empty());
            let r_count = rbranches.len();
            let section_key = format!("remote:{rname}");
            rows.push(BranchListRow::SectionHeader {
                kind: BranchSectionKind::Remote(rname.clone()),
                label: rname,
                subtitle: url,
                count: r_count,
                expanded: r_expanded,
            });
            if r_expanded {
                append_slash_tree_rows(
                    &section_key,
                    rbranches,
                    &self.branches_expanded_folders,
                    force_expand,
                    &mut rows,
                    &|leaves| {
                        leaves.sort_by(|a, b| {
                            a.0.to_lowercase().cmp(&b.0.to_lowercase()).then_with(|| a.0.cmp(&b.0))
                        });
                    },
                    &|display_name, depth, name| BranchListRow::RemoteBranch { name, display_name, depth },
                );
            }
        }

        let tags_expanded = self.branches_tags_expanded || (force_expand && !tag_items.is_empty());
        rows.push(BranchListRow::SectionHeader {
            kind: BranchSectionKind::Tags,
            label: cat.t("branches.tab_tags").to_string(),
            subtitle: None,
            count: tags_count,
            expanded: tags_expanded,
        });
        if tags_expanded {
            let ungrouped =
                self.tag_groups.append_rows(tag_items, &self.branches_expanded_folders, force_expand, &mut rows);
            append_slash_tree_rows(
                "tags",
                ungrouped,
                &self.branches_expanded_folders,
                force_expand,
                &mut rows,
                &|leaves| {
                    leaves.sort_by(|a, b| {
                        crate::state::repo_tab::tag_groups::compare_tags_newest_first(&a.0, a.1, &b.0, b.1)
                    });
                },
                &|display_name, depth, tag| BranchListRow::Tag { name: tag.name.clone(), display_name, depth },
            );
        }

        let row_sizes = Rc::new(vec![size(px(0.0), px(BRANCH_ROW_HEIGHT)); rows.len()]);
        let rows_rc = Rc::new(rows);
        self.filtered_branches_cache =
            Some(FilteredBranchesCache { key, rows: rows_rc.clone(), row_sizes: row_sizes.clone(), counts });
        (rows_rc, row_sizes, counts)
    }
}
