use crate::error::{GitError, GitResult};
use crate::interactive_rebase::{RebaseAction, RebaseTodoItem};
use crate::repo::GitRepository;
use crate::runner::GitCommandSpec;
use std::collections::HashSet;

impl GitRepository {
    /// Squashes an arbitrary set of `>= 2` selected commits on the current branch history
    /// (contiguous range OR non-contiguous Ctrl-selected commits) into a single commit
    /// with `new_message`, preserving all other commits in order.
    pub fn squash_selected_commits(&self, revs: &[String], new_message: &str) -> GitResult<()> {
        if new_message.trim().is_empty() {
            return Err(GitError::InvalidInput(
                "squashed commit message cannot be empty".to_string(),
            ));
        }
        let (base, items, selected) = self.resolve_selected_rebase_items(revs)?;
        let Some(first_pos) = items.iter().position(|i| selected.contains(&i.hash)) else {
            return Err(GitError::InvalidInput(
                "selected commits are not on the current branch history".to_string(),
            ));
        };

        let mut plan: Vec<RebaseTodoItem> = items[..first_pos].to_vec();
        let mut picked = Vec::new();
        let mut unselected_after = Vec::new();
        for item in &items[first_pos..] {
            if selected.contains(&item.hash) {
                picked.push(item.clone());
            } else {
                unselected_after.push(item.clone());
            }
        }
        if picked.len() < 2 {
            return Err(GitError::InvalidInput(
                "select at least two commits to squash".to_string(),
            ));
        }
        let last_idx = picked.len() - 1;
        for (idx, item) in picked.iter_mut().enumerate().skip(1) {
            if idx == last_idx {
                item.action = RebaseAction::Squash;
                item.new_message = Some(new_message.to_string());
            } else {
                item.action = RebaseAction::Fixup;
            }
        }
        plan.extend(picked);
        plan.extend(unselected_after);
        self.execute_interactive_rebase(&base, &plan, true)
    }

    /// Collects the full messages of the selected commits in chronological order (oldest first),
    /// separated by blank lines, to pre-populate the Squash dialog textarea.
    pub fn combined_messages_for_commits(&self, revs: &[String]) -> String {
        let ordered_shas: Vec<String> = match self.resolve_selected_rebase_items(revs) {
            Ok((_, items, selected)) => items
                .into_iter()
                .filter(|i| selected.contains(&i.hash))
                .map(|i| i.hash)
                .collect(),
            Err(_) => revs.to_vec(),
        };
        let mut parts = Vec::new();
        for sha in ordered_shas {
            if let Ok(msg) = self.commit_full_message(&sha) {
                let trimmed = msg.trim();
                if !trimmed.is_empty() {
                    parts.push(trimmed.to_string());
                }
            }
        }
        parts.join("\n\n")
    }

    fn resolve_selected_rebase_items(
        &self,
        revs: &[String],
    ) -> GitResult<(String, Vec<RebaseTodoItem>, HashSet<String>)> {
        let mut selected = HashSet::new();
        let mut unique_shas = Vec::new();
        for rev in revs {
            let full = self.resolve_full_sha(rev)?;
            if selected.insert(full.clone()) {
                unique_shas.push(full);
            }
        }
        if unique_shas.len() < 2 {
            return Err(GitError::InvalidInput(
                "select at least two commits to squash".to_string(),
            ));
        }

        let mut mb_args = vec!["merge-base".to_string(), "--octopus".to_string()];
        mb_args.extend(unique_shas.iter().cloned());
        let mb_out = self
            .runner
            .run(&GitCommandSpec::new(&self.root, mb_args).silent())
            .map_err(|_| {
                GitError::InvalidInput(
                    "selected commits must share a common history on the current branch"
                        .to_string(),
                )
            })?;
        let mb_sha = mb_out.stdout_lossy().trim().to_string();
        if mb_sha.is_empty() {
            return Err(GitError::InvalidInput(
                "selected commits must share a common history on the current branch".to_string(),
            ));
        }

        let base = if selected.contains(&mb_sha) {
            self.rebase_base_for_commit(&mb_sha)?
        } else {
            mb_sha
        };
        let items = self.prepare_interactive_rebase(&base)?;
        if !unique_shas
            .iter()
            .all(|sha| items.iter().any(|item| &item.hash == sha))
        {
            return Err(GitError::InvalidInput(
                "all selected commits must belong to the current branch history".to_string(),
            ));
        }
        Ok((base, items, selected))
    }
}
