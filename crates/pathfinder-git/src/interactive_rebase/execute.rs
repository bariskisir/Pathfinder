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

        // Prepare message queue for Reword and Squash/Fixup chains (consumed sequentially by GIT_EDITOR).
        let msg_dir = work.path().join("msgs");
        fs::create_dir_all(&msg_dir)?;
        let mut msg_idx = 0usize;
        let mut idx = 0usize;
        while idx < items.len() {
            match items[idx].action {
                RebaseAction::Reword => {
                    write_queued_message(&msg_dir, &mut msg_idx, &items[idx], None)?;
                    idx += 1;
                }
                RebaseAction::Pick | RebaseAction::Edit => {
                    // Check if followed by a contiguous squash/fixup chain (ignoring drops).
                    let mut j = idx + 1;
                    let mut chain_has_squash = false;
                    let mut chain_msg: Option<String> = None;
                    let mut fallback_subject = items[idx].subject.clone();
                    while j < items.len() {
                        match items[j].action {
                            RebaseAction::Drop => {
                                j += 1;
                            }
                            RebaseAction::Squash => {
                                chain_has_squash = true;
                                if let Some(m) = items[j]
                                    .new_message
                                    .as_ref()
                                    .filter(|m| !m.trim().is_empty())
                                {
                                    chain_msg = Some(m.clone());
                                }
                                fallback_subject = items[j].subject.clone();
                                j += 1;
                            }
                            RebaseAction::Fixup => {
                                j += 1;
                            }
                            RebaseAction::Pick | RebaseAction::Reword | RebaseAction::Edit => break,
                        }
                    }
                    if chain_has_squash {
                        write_queued_message(
                            &msg_dir,
                            &mut msg_idx,
                            &items[idx],
                            chain_msg.or(Some(fallback_subject)),
                        )?;
                    }
                    idx = j;
                }
                RebaseAction::Squash | RebaseAction::Fixup | RebaseAction::Drop => {
                    idx += 1;
                }
            }
        }

        let todo_sh = sh_single_quote(&to_sh_path(&todo_path));
        let msg_dir_sh = sh_single_quote(&to_sh_path(&msg_dir));
        let seq_script_path = work.path().join("seq_editor.sh");
        let seq_script = format!("#!/bin/sh\ncp {todo_sh} \"$1\"\n");
        fs::write(&seq_script_path, seq_script)?;

        let msg_script_path = work.path().join("msg_editor.sh");
        let msg_script = format!(
            "#!/bin/sh\nfor f in {msg_dir_sh}/*.txt; do\n  if [ -f \"$f\" ]; then\n    cp \"$f\" \"$1\"\n    rm -f \"$f\"\n    exit 0\n  fi\ndone\nexit 0\n"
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

        let seq_cmd = format!("sh {}", sh_single_quote(&to_sh_path(&seq_script_path)));
        let msg_cmd = format!("sh {}", sh_single_quote(&to_sh_path(&msg_script_path)));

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
        let todo_sh = sh_single_quote(&to_sh_path(&todo_path));
        let seq_script_path = work.path().join("seq_editor.sh");
        fs::write(
            &seq_script_path,
            format!("#!/bin/sh\ncp {todo_sh} \"$1\"\n"),
        )?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&seq_script_path, fs::Permissions::from_mode(0o755))?;
        }

        let seq_cmd = format!("sh {}", sh_single_quote(&to_sh_path(&seq_script_path)));
        self.runner().run(
            &GitCommandSpec::new(self.root(), ["rebase", "-i", "--autostash", base_ref])
                .with_env("GIT_SEQUENCE_EDITOR", seq_cmd),
        )?;
        Ok(())
    }
}

fn sh_single_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

fn write_queued_message(
    msg_dir: &std::path::Path,
    msg_idx: &mut usize,
    item: &RebaseTodoItem,
    override_msg: Option<String>,
) -> GitResult<()> {
    let msg_file = msg_dir.join(format!("{:04}.txt", *msg_idx));
    let text = override_msg
        .filter(|m| !m.trim().is_empty())
        .or_else(|| item.new_message.clone().filter(|m| !m.trim().is_empty()))
        .unwrap_or_else(|| item.subject.clone());
    fs::write(msg_file, format!("{}\n", text.trim_end()))?;
    *msg_idx += 1;
    Ok(())
}
