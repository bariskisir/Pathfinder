use crate::error::{GitError, GitResult};
use crate::repo::GitRepository;
use crate::runner::GitCommandSpec;

impl GitRepository {
    pub fn subtree_add(
        &self,
        prefix: &str,
        repository: &str,
        refspec: &str,
        squash: bool,
    ) -> GitResult<()> {
        validate_subtree_prefix(prefix)?;
        let mut args = vec![
            "subtree".to_string(),
            "add".to_string(),
            "--prefix".to_string(),
            prefix.trim().to_string(),
            repository.trim().to_string(),
            refspec.trim().to_string(),
        ];
        if squash {
            args.push("--squash".to_string());
        }
        self.runner.run(&GitCommandSpec::new(&self.root, args))?;
        Ok(())
    }

    pub fn subtree_pull(
        &self,
        prefix: &str,
        repository: &str,
        refspec: &str,
        squash: bool,
    ) -> GitResult<()> {
        validate_subtree_prefix(prefix)?;
        let mut args = vec![
            "subtree".to_string(),
            "pull".to_string(),
            "--prefix".to_string(),
            prefix.trim().to_string(),
            repository.trim().to_string(),
            refspec.trim().to_string(),
        ];
        if squash {
            args.push("--squash".to_string());
        }
        self.runner.run(&GitCommandSpec::new(&self.root, args))?;
        Ok(())
    }

    pub fn subtree_push(&self, prefix: &str, repository: &str, refspec: &str) -> GitResult<()> {
        validate_subtree_prefix(prefix)?;
        self.runner.run(&GitCommandSpec::new(
            &self.root,
            [
                "subtree",
                "push",
                "--prefix",
                prefix.trim(),
                repository.trim(),
                refspec.trim(),
            ],
        ))?;
        Ok(())
    }

    pub fn subtree_split(&self, prefix: &str, target_branch: &str) -> GitResult<String> {
        validate_subtree_prefix(prefix)?;
        let out = self.runner.run(&GitCommandSpec::new(
            &self.root,
            [
                "subtree",
                "split",
                "--prefix",
                prefix.trim(),
                "-b",
                target_branch.trim(),
            ],
        ))?;
        Ok(out.stdout_lossy().trim().to_string())
    }
}

fn validate_subtree_prefix(prefix: &str) -> GitResult<()> {
    if prefix.trim().is_empty() {
        return Err(GitError::InvalidInput(
            "subtree prefix directory cannot be empty".into(),
        ));
    }
    Ok(())
}
