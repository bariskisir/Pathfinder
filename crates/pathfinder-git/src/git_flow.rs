use crate::error::{GitError, GitResult};
use crate::repo::{GitRepository, MergeMode};
use serde::{Deserialize, Serialize};

/// Git-Flow branching model complexity: Light (feature branches off main dev branch)
/// or Full (feature, release, hotfix, and support branches with `develop` + `master`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GitFlowMode {
    Light,
    #[default]
    Full,
}

fn default_remote() -> String {
    "origin".to_string()
}

fn default_support_prefix() -> String {
    "support/".to_string()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GitFlowConfig {
    #[serde(default)]
    pub mode: GitFlowMode,
    pub master_branch: String,
    pub develop_branch: String,
    #[serde(default = "default_remote")]
    pub remote: String,
    pub feature_prefix: String,
    pub release_prefix: String,
    pub hotfix_prefix: String,
    #[serde(default = "default_support_prefix")]
    pub support_prefix: String,
    pub version_tag_prefix: String,
}

impl Default for GitFlowConfig {
    fn default() -> Self {
        Self {
            mode: GitFlowMode::Full,
            master_branch: "main".to_string(),
            develop_branch: "develop".to_string(),
            remote: default_remote(),
            feature_prefix: "feature/".to_string(),
            release_prefix: "release/".to_string(),
            hotfix_prefix: "hotfix/".to_string(),
            support_prefix: default_support_prefix(),
            version_tag_prefix: "v".to_string(),
        }
    }
}

impl GitRepository {
    pub fn git_flow_config(&self) -> GitResult<Option<GitFlowConfig>> {
        let Some(master) = self.config_get("gitflow.branch.master")? else {
            return Ok(None);
        };
        let mode = match self.config_get("gitflow.mode")?.as_deref() {
            Some("light") => GitFlowMode::Light,
            _ => GitFlowMode::Full,
        };
        let develop = self
            .config_get("gitflow.branch.develop")?
            .unwrap_or_else(|| {
                if mode == GitFlowMode::Light {
                    master.clone()
                } else {
                    "develop".to_string()
                }
            });
        let remote = self
            .config_get("gitflow.remote")?
            .unwrap_or_else(default_remote);
        let feature_prefix = self
            .config_get("gitflow.prefix.feature")?
            .unwrap_or_else(|| "feature/".to_string());
        let release_prefix = self
            .config_get("gitflow.prefix.release")?
            .unwrap_or_else(|| "release/".to_string());
        let hotfix_prefix = self
            .config_get("gitflow.prefix.hotfix")?
            .unwrap_or_else(|| "hotfix/".to_string());
        let support_prefix = self
            .config_get("gitflow.prefix.support")?
            .unwrap_or_else(default_support_prefix);
        let version_tag_prefix = self
            .config_get("gitflow.prefix.versiontag")?
            .unwrap_or_else(|| "v".to_string());

        Ok(Some(GitFlowConfig {
            mode,
            master_branch: master,
            develop_branch: develop,
            remote,
            feature_prefix,
            release_prefix,
            hotfix_prefix,
            support_prefix,
            version_tag_prefix,
        }))
    }

    pub fn git_flow_init(&self, cfg: &GitFlowConfig) -> GitResult<()> {
        let mode_str = match cfg.mode {
            GitFlowMode::Light => "light",
            GitFlowMode::Full => "full",
        };
        let effective_develop = if cfg.mode == GitFlowMode::Light {
            cfg.master_branch.as_str()
        } else {
            cfg.develop_branch.as_str()
        };
        self.config_set_local("gitflow.mode", mode_str)?;
        self.config_set_local("gitflow.branch.master", &cfg.master_branch)?;
        self.config_set_local("gitflow.branch.develop", effective_develop)?;
        self.config_set_local("gitflow.remote", &cfg.remote)?;
        self.config_set_local("gitflow.prefix.feature", &cfg.feature_prefix)?;
        self.config_set_local("gitflow.prefix.release", &cfg.release_prefix)?;
        self.config_set_local("gitflow.prefix.hotfix", &cfg.hotfix_prefix)?;
        self.config_set_local("gitflow.prefix.support", &cfg.support_prefix)?;
        self.config_set_local("gitflow.prefix.versiontag", &cfg.version_tag_prefix)?;

        if cfg.mode == GitFlowMode::Full {
            let branches = self.list_branches()?;
            let has_develop = branches
                .iter()
                .any(|b| !b.is_remote && b.name == cfg.develop_branch);
            if !has_develop {
                self.create_branch(&cfg.develop_branch, Some(&cfg.master_branch), true)?;
            }
        }
        Ok(())
    }

    fn require_git_flow(&self) -> GitResult<GitFlowConfig> {
        self.git_flow_config()?.ok_or_else(|| {
            GitError::InvalidInput("Git-Flow is not configured for this repository".to_string())
        })
    }

    pub fn git_flow_start_feature(&self, name: &str) -> GitResult<String> {
        self.git_flow_start_feature_from(name, None)
    }

    pub fn git_flow_start_feature_from(&self, name: &str, base: Option<&str>) -> GitResult<String> {
        let cfg = self.require_git_flow()?;
        let branch = format!("{}{}", cfg.feature_prefix, name.trim());
        let default_base = if cfg.mode == GitFlowMode::Light {
            cfg.master_branch.as_str()
        } else {
            cfg.develop_branch.as_str()
        };
        let start_point = base
            .filter(|b| !b.trim().is_empty())
            .unwrap_or(default_base);
        self.create_branch(&branch, Some(start_point), true)?;
        Ok(branch)
    }

    /// Integrates the configured development branch (`develop` or main dev branch in Light mode)
    /// into the currently checked-out feature branch.
    pub fn git_flow_integrate_develop(&self) -> GitResult<()> {
        let cfg = self.require_git_flow()?;
        let target = if cfg.mode == GitFlowMode::Light {
            cfg.master_branch.as_str()
        } else {
            cfg.develop_branch.as_str()
        };
        self.merge(target, MergeMode::Default, false)
    }

    pub fn git_flow_finish_feature(&self, name: &str, delete_branch: bool) -> GitResult<()> {
        let cfg = self.require_git_flow()?;
        let branch = if name.starts_with(&cfg.feature_prefix) {
            name.to_string()
        } else {
            format!("{}{}", cfg.feature_prefix, name.trim())
        };
        let target = if cfg.mode == GitFlowMode::Light {
            cfg.master_branch.as_str()
        } else {
            cfg.develop_branch.as_str()
        };
        self.checkout(target)?;
        self.merge(&branch, MergeMode::NoFastForward, false)?;
        if delete_branch {
            self.delete_branch(&branch, false)?;
        }
        Ok(())
    }

    pub fn git_flow_start_release(&self, version: &str) -> GitResult<String> {
        self.git_flow_start_release_from(version, None)
    }

    pub fn git_flow_start_release_from(
        &self,
        version: &str,
        base: Option<&str>,
    ) -> GitResult<String> {
        let cfg = self.require_git_flow()?;
        let branch = format!("{}{}", cfg.release_prefix, version.trim());
        let start_point = base
            .filter(|b| !b.trim().is_empty())
            .unwrap_or(cfg.develop_branch.as_str());
        self.create_branch(&branch, Some(start_point), true)?;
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

        if cfg.develop_branch != cfg.master_branch {
            self.checkout(&cfg.develop_branch)?;
            self.merge(&branch, MergeMode::NoFastForward, false)?;
        }

        if delete_branch {
            self.delete_branch(&branch, false)?;
        }
        Ok(tag_name)
    }

    pub fn git_flow_start_hotfix(&self, version: &str) -> GitResult<String> {
        self.git_flow_start_hotfix_from(version, None)
    }

    pub fn git_flow_start_hotfix_from(
        &self,
        version: &str,
        base: Option<&str>,
    ) -> GitResult<String> {
        let cfg = self.require_git_flow()?;
        let branch = format!("{}{}", cfg.hotfix_prefix, version.trim());
        let start_point = base
            .filter(|b| !b.trim().is_empty())
            .unwrap_or(cfg.master_branch.as_str());
        self.create_branch(&branch, Some(start_point), true)?;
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

        if cfg.develop_branch != cfg.master_branch {
            self.checkout(&cfg.develop_branch)?;
            self.merge(&branch, MergeMode::NoFastForward, false)?;
        }

        if delete_branch {
            self.delete_branch(&branch, false)?;
        }
        Ok(tag_name)
    }

    /// Starts a long-lived support branch forked from `base` (defaults to configured `master_branch`).
    pub fn git_flow_start_support(&self, name: &str, base: Option<&str>) -> GitResult<String> {
        let cfg = self.require_git_flow()?;
        let branch = format!("{}{}", cfg.support_prefix, name.trim());
        let start_point = base
            .filter(|b| !b.trim().is_empty())
            .unwrap_or(cfg.master_branch.as_str());
        self.create_branch(&branch, Some(start_point), true)?;
        Ok(branch)
    }
}
