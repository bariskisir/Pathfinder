use crate::error::{GitError, GitResult};
use crate::repo::{GitRepository, MergeMode};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GitFlowConfig {
    pub master_branch: String,
    pub develop_branch: String,
    pub feature_prefix: String,
    pub release_prefix: String,
    pub hotfix_prefix: String,
    pub version_tag_prefix: String,
}

impl Default for GitFlowConfig {
    fn default() -> Self {
        Self {
            master_branch: "main".to_string(),
            develop_branch: "develop".to_string(),
            feature_prefix: "feature/".to_string(),
            release_prefix: "release/".to_string(),
            hotfix_prefix: "hotfix/".to_string(),
            version_tag_prefix: "v".to_string(),
        }
    }
}

impl GitRepository {
    pub fn git_flow_config(&self) -> GitResult<Option<GitFlowConfig>> {
        let Some(master) = self.config_get("gitflow.branch.master")? else {
            return Ok(None);
        };
        let develop = self
            .config_get("gitflow.branch.develop")?
            .unwrap_or_else(|| "develop".to_string());
        let feature_prefix = self
            .config_get("gitflow.prefix.feature")?
            .unwrap_or_else(|| "feature/".to_string());
        let release_prefix = self
            .config_get("gitflow.prefix.release")?
            .unwrap_or_else(|| "release/".to_string());
        let hotfix_prefix = self
            .config_get("gitflow.prefix.hotfix")?
            .unwrap_or_else(|| "hotfix/".to_string());
        let version_tag_prefix = self
            .config_get("gitflow.prefix.versiontag")?
            .unwrap_or_else(|| "v".to_string());

        Ok(Some(GitFlowConfig {
            master_branch: master,
            develop_branch: develop,
            feature_prefix,
            release_prefix,
            hotfix_prefix,
            version_tag_prefix,
        }))
    }

    pub fn git_flow_init(&self, cfg: &GitFlowConfig) -> GitResult<()> {
        self.config_set_local("gitflow.branch.master", &cfg.master_branch)?;
        self.config_set_local("gitflow.branch.develop", &cfg.develop_branch)?;
        self.config_set_local("gitflow.prefix.feature", &cfg.feature_prefix)?;
        self.config_set_local("gitflow.prefix.release", &cfg.release_prefix)?;
        self.config_set_local("gitflow.prefix.hotfix", &cfg.hotfix_prefix)?;
        self.config_set_local("gitflow.prefix.versiontag", &cfg.version_tag_prefix)?;

        let branches = self.list_branches()?;
        let has_develop = branches
            .iter()
            .any(|b| !b.is_remote && b.name == cfg.develop_branch);
        if !has_develop {
            self.create_branch(&cfg.develop_branch, Some(&cfg.master_branch), true)?;
        }
        Ok(())
    }

    fn require_git_flow(&self) -> GitResult<GitFlowConfig> {
        self.git_flow_config()?.ok_or_else(|| {
            GitError::InvalidInput("Git-Flow is not configured for this repository".to_string())
        })
    }

    pub fn git_flow_start_feature(&self, name: &str) -> GitResult<String> {
        let cfg = self.require_git_flow()?;
        let branch = format!("{}{}", cfg.feature_prefix, name.trim());
        self.create_branch(&branch, Some(&cfg.develop_branch), true)?;
        Ok(branch)
    }

    pub fn git_flow_finish_feature(&self, name: &str, delete_branch: bool) -> GitResult<()> {
        let cfg = self.require_git_flow()?;
        let branch = if name.starts_with(&cfg.feature_prefix) {
            name.to_string()
        } else {
            format!("{}{}", cfg.feature_prefix, name.trim())
        };
        self.checkout(&cfg.develop_branch)?;
        self.merge(&branch, MergeMode::NoFastForward, false)?;
        if delete_branch {
            self.delete_branch(&branch, false)?;
        }
        Ok(())
    }

    pub fn git_flow_start_release(&self, version: &str) -> GitResult<String> {
        let cfg = self.require_git_flow()?;
        let branch = format!("{}{}", cfg.release_prefix, version.trim());
        self.create_branch(&branch, Some(&cfg.develop_branch), true)?;
        Ok(branch)
    }

    pub fn git_flow_finish_release(
        &self,
        version: &str,
        tag_message: Option<&str>,
        delete_branch: bool,
    ) -> GitResult<String> {
        let cfg = self.require_git_flow()?;
        let ver = version
            .trim()
            .strip_prefix(&cfg.release_prefix)
            .unwrap_or(version.trim());
        let branch = format!("{}{}", cfg.release_prefix, ver);
        let tag_name = format!("{}{}", cfg.version_tag_prefix, ver);

        self.checkout(&cfg.master_branch)?;
        self.merge(&branch, MergeMode::NoFastForward, false)?;
        let msg = tag_message.filter(|m| !m.trim().is_empty()).unwrap_or(ver);
        self.create_tag(&tag_name, None, Some(msg))?;

        self.checkout(&cfg.develop_branch)?;
        self.merge(&branch, MergeMode::NoFastForward, false)?;

        if delete_branch {
            self.delete_branch(&branch, false)?;
        }
        Ok(tag_name)
    }

    pub fn git_flow_start_hotfix(&self, version: &str) -> GitResult<String> {
        let cfg = self.require_git_flow()?;
        let branch = format!("{}{}", cfg.hotfix_prefix, version.trim());
        self.create_branch(&branch, Some(&cfg.master_branch), true)?;
        Ok(branch)
    }

    pub fn git_flow_finish_hotfix(
        &self,
        version: &str,
        tag_message: Option<&str>,
        delete_branch: bool,
    ) -> GitResult<String> {
        let cfg = self.require_git_flow()?;
        let ver = version
            .trim()
            .strip_prefix(&cfg.hotfix_prefix)
            .unwrap_or(version.trim());
        let branch = format!("{}{}", cfg.hotfix_prefix, ver);
        let tag_name = format!("{}{}", cfg.version_tag_prefix, ver);

        self.checkout(&cfg.master_branch)?;
        self.merge(&branch, MergeMode::NoFastForward, false)?;
        let msg = tag_message.filter(|m| !m.trim().is_empty()).unwrap_or(ver);
        self.create_tag(&tag_name, None, Some(msg))?;

        self.checkout(&cfg.develop_branch)?;
        self.merge(&branch, MergeMode::NoFastForward, false)?;

        if delete_branch {
            self.delete_branch(&branch, false)?;
        }
        Ok(tag_name)
    }
}
