use super::{RebaseAction, RebaseTodoItem, format_rebase_todo, to_sh_path};
use crate::error::{GitError, GitResult};
use crate::repo::GitRepository;
use crate::runner::GitCommandSpec;
use std::fs;
use tempfile::TempDir;

impl GitRepository {
    /// Executes a full non-interactive `git rebase -i` driven by the visual `items` plan.
    /// Supports reorder, pick, reword, edit, squash, fixup, and drop cross-platform
    /// (including `base_ref == "--root"`).
    pub fn execute_interactive_rebase(
        &self,
        base_ref: &str,
        items: &[RebaseTodoItem],
        autostash: bool,
    ) -> GitResult<()> {
        if items.is_empty() {
            return Err(GitError::InvalidInput(
                "interactive rebase plan has no commits".to_string(),
            ));
        }

        let work = TempDir::new()?;
        let todo_path = work.path().join("todo.txt");
        let todo_text = format_rebase_todo(items);
        fs::write(&todo_path, todo_text)?;

        // Prepare message queue for Reword and Squash actions (consumed sequentially by GIT_EDITOR).
        let msg_dir = work.path().join("msgs");
        fs::create_dir_all(&msg_dir)?;
        let mut msg_idx = 0usize;
        for (idx, item) in items.iter().enumerate() {
            let needs_editor = match item.action {
                RebaseAction::Reword => true,
                RebaseAction::Squash => {
                    // Git opens editor once after a contiguous run of squash/fixup commits.
                    let next_is_squash = items.get(idx + 1).is_some_and(|n| {
                        matches!(n.action, RebaseAction::Squash | RebaseAction::Fixup)
                    });
                    !next_is_squash
                }
                _ => false,
            };
            if needs_editor {
                let msg_file = msg_dir.join(format!("{msg_idx:04}.txt"));
                let text = item
                    .new_message
                    .clone()
                    .filter(|m| !m.trim().is_empty())
                    .unwrap_or_else(|| item.subject.clone());
                fs::write(msg_file, format!("{}\n", text.trim_end()))?;
                msg_idx += 1;
            }
        }

        let seq_script_path = work.path().join("seq_editor.sh");
        let seq_script = format!("#!/bin/sh\ncp \"{}\" \"$1\"\n", to_sh_path(&todo_path));
        fs::write(&seq_script_path, seq_script)?;

        let msg_script_path = work.path().join("msg_editor.sh");
        let msg_script = format!(
            "#!/bin/sh\nfor f in \"{}\"/*.txt; do\n  if [ -f \"$f\" ]; then\n    cp \"$f\" \"$1\"\n    rm -f \"$f\"\n    exit 0\n  fi\ndone\nexit 0\n",
            to_sh_path(&msg_dir)
        );
        fs::write(&msg_script_path, msg_script)?;

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&seq_script_path, fs::Permissions::from_mode(0o755))?;
            fs::set_permissions(&msg_script_path, fs::Permissions::from_mode(0o755))?;
        }

        let mut args = vec!["rebase".to_string(), "-i".to_string()];
        if autostash {
            args.push("--autostash".to_string());
        }
        args.push(base_ref.to_string());

        let seq_cmd = format!("sh \"{}\"", to_sh_path(&seq_script_path));
        let msg_cmd = format!("sh \"{}\"", to_sh_path(&msg_script_path));

        self.runner().run(
            &GitCommandSpec::new(self.root(), args)
                .with_env("GIT_SEQUENCE_EDITOR", seq_cmd)
                .with_env("GIT_EDITOR", msg_cmd),
        )?;
        Ok(())
    }

    /// Rewrites the author of an ancestor commit via non-interactive rebase `exec`.
    pub(crate) fn execute_edit_author_rebase(
        &self,
        base_ref: &str,
        target_full_sha: &str,
        author_spec: &str,
    ) -> GitResult<()> {
        let items = self.prepare_interactive_rebase(base_ref)?;
        if !items.iter().any(|i| i.hash == target_full_sha) {
            return Err(GitError::InvalidInput(format!(
                "commit `{target_full_sha}` is not an ancestor of HEAD"
            )));
        }

        let escaped_author = author_spec.replace('\'', "'\\''");
        let mut todo_text = String::new();
        for item in &items {
            let subj = item.subject.replace('\n', " ");
            todo_text.push_str(&format!("pick {} {}\n", item.hash, subj));
            if item.hash == target_full_sha {
                todo_text.push_str(&format!(
                    "exec git commit --amend --no-edit --author='{escaped_author}'\n"
                ));
            }
        }

        let work = TempDir::new()?;
        let todo_path = work.path().join("todo.txt");
        fs::write(&todo_path, todo_text)?;
        let seq_script_path = work.path().join("seq_editor.sh");
        fs::write(
            &seq_script_path,
            format!("#!/bin/sh\ncp \"{}\" \"$1\"\n", to_sh_path(&todo_path)),
        )?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&seq_script_path, fs::Permissions::from_mode(0o755))?;
        }

        let seq_cmd = format!("sh \"{}\"", to_sh_path(&seq_script_path));
        self.runner().run(
            &GitCommandSpec::new(self.root(), ["rebase", "-i", "--autostash", base_ref])
                .with_env("GIT_SEQUENCE_EDITOR", seq_cmd),
        )?;
        Ok(())
    }
}
