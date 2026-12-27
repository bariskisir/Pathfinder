use super::{CommitOptions, GitCommandSpec, GitRepository, GitResult};

impl GitRepository {
    pub(crate) fn commit_selection(
        &self,
        options: &CommitOptions,
        include: &[String],
        exclude: &[String],
    ) -> GitResult<String> {
        if include.is_empty() && exclude.is_empty() {
            return self.commit(options);
        }
        let temp = tempfile::Builder::new().prefix("commit-").tempdir_in(&self.git_dir)?;
        let index = temp.path().join("index");
        let original = self.git_dir.join("index");
        if original.try_exists()? {
            std::fs::copy(&original, &index)?;
        }
        let index = index.to_string_lossy();
        let paths = |cmd: &[&str], names: &[String]| {
            let mut data = names.join("\0").into_bytes();
            data.push(0);
            GitCommandSpec::new(
                &self.root,
                cmd.iter().copied().chain(["--pathspec-from-file=-", "--pathspec-file-nul"]),
            )
            .literal_paths()
            .with_stdin(data)
        };
        if !exclude.is_empty() {
            self.runner.run(&paths(&["reset", "-q"], exclude).with_env("GIT_INDEX_FILE", index.as_ref()))?;
        }
        if !include.is_empty() {
            self.runner.run(&paths(&["add"], include).with_env("GIT_INDEX_FILE", index.as_ref()))?;
        }
        let sha = self.commit_in_index(options, Some(&index))?;
        if !include.is_empty() {
            self.runner.run(&paths(&["reset", "-q", &sha], include))?;
        }
        Ok(sha)
    }
}
