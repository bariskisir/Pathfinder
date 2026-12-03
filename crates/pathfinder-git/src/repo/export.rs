use crate::diff::{DiffOptions, DiffScope, FileDiff};
use crate::error::GitResult;
use crate::repo::GitRepository;
use crate::runner::GitCommandSpec;
use std::fs;
use std::path::Path;

impl GitRepository {
    pub fn compare_refs(
        &self,
        base_ref: &str,
        target_ref: &str,
        opts: &DiffOptions,
    ) -> GitResult<Vec<FileDiff>> {
        self.diff(
            &DiffScope::Range {
                base: base_ref.to_string(),
                target: target_ref.to_string(),
            },
            None,
            opts,
        )
    }

    pub fn export_patch(&self, staged_only: bool, output_path: &Path) -> GitResult<()> {
        let mut args = vec![
            "diff".to_string(),
            "--no-ext-diff".to_string(),
            "--binary".to_string(),
        ];
        if staged_only {
            args.push("--cached".to_string());
        }
        let out = self.runner.run(&GitCommandSpec::new(&self.root, args))?;
        fs::write(output_path, out.stdout)?;
        Ok(())
    }

    pub fn apply_patch_file(&self, patch_path: &Path, check_only: bool) -> GitResult<()> {
        let mut args = vec!["apply".to_string()];
        if check_only {
            args.push("--check".to_string());
        }
        args.push(patch_path.to_string_lossy().into_owned());
        self.runner.run(&GitCommandSpec::new(&self.root, args))?;
        Ok(())
    }

    /// Exports one or more commits as mailbox patches (`git format-patch`).
    pub fn format_patch(&self, rev_spec: &str, output_dir: &Path) -> GitResult<Vec<String>> {
        fs::create_dir_all(output_dir)?;
        let out_str = output_dir.to_string_lossy().into_owned();
        let out = self.runner.run(&GitCommandSpec::new(
            &self.root,
            ["format-patch", "-o", &out_str, rev_spec],
        ))?;
        Ok(out
            .stdout_lossy()
            .lines()
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty())
            .collect())
    }

    /// Applies mailbox patches with `git am`.
    pub fn apply_mailbox(&self, patch_path: &Path) -> GitResult<()> {
        let p = patch_path.to_string_lossy().into_owned();
        self.runner
            .run(&GitCommandSpec::new(&self.root, ["am", &p]))?;
        Ok(())
    }

    pub fn create_archive(&self, treeish: &str, output_path: &Path) -> GitResult<()> {
        let out_str = output_path.to_string_lossy().into_owned();
        self.runner.run(&GitCommandSpec::new(
            &self.root,
            ["archive", "--output", &out_str, treeish],
        ))?;
        Ok(())
    }

    /// Creates a portable Git bundle containing the requested refs (e.g. `--all` or `HEAD`).
    pub fn create_bundle(&self, output_path: &Path, rev_args: &[&str]) -> GitResult<()> {
        let out_str = output_path.to_string_lossy().into_owned();
        let mut args = vec!["bundle".to_string(), "create".to_string(), out_str];
        if rev_args.is_empty() {
            args.push("--all".to_string());
        } else {
            args.extend(rev_args.iter().map(|s| (*s).to_string()));
        }
        self.runner.run(&GitCommandSpec::new(&self.root, args))?;
        Ok(())
    }

    /// Verifies a `.bundle` file against the current repository.
    pub fn verify_bundle(&self, bundle_path: &Path) -> GitResult<String> {
        let p = bundle_path.to_string_lossy().into_owned();
        let out = self
            .runner
            .run(&GitCommandSpec::new(&self.root, ["bundle", "verify", &p]))?;
        Ok(format!("{}{}", out.stdout_lossy(), out.stderr_lossy()))
    }
}
