use crate::error::GitResult;
use crate::repo::GitRepository;
use crate::runner::GitCommandSpec;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SparseCheckoutInfo {
    pub enabled: bool,
    pub cone_mode: bool,
    pub patterns: Vec<String>,
}

impl GitRepository {
    pub fn sparse_checkout_status(&self) -> GitResult<SparseCheckoutInfo> {
        let enabled = self
            .config_get("core.sparseCheckout")?
            .is_some_and(|v| v.eq_ignore_ascii_case("true"));
        let cone_mode = self
            .config_get("core.sparseCheckoutCone")?
            .is_some_and(|v| v.eq_ignore_ascii_case("true"));

        let patterns = if enabled {
            let out = self
                .runner
                .run_raw(&GitCommandSpec::new(&self.root, ["sparse-checkout", "list"]).silent())?;
            if out.success {
                out.stdout_lossy()
                    .lines()
                    .map(|l| l.trim().to_string())
                    .filter(|l| !l.is_empty())
                    .collect()
            } else {
                Vec::new()
            }
        } else {
            Vec::new()
        };

        Ok(SparseCheckoutInfo {
            enabled,
            cone_mode,
            patterns,
        })
    }

    pub fn sparse_checkout_init(&self, cone: bool) -> GitResult<()> {
        let mode = if cone { "--cone" } else { "--no-cone" };
        self.runner.run(&GitCommandSpec::new(
            &self.root,
            ["sparse-checkout", "init", mode],
        ))?;
        Ok(())
    }

    pub fn sparse_checkout_set(&self, patterns: &[String], cone: bool) -> GitResult<()> {
        let mut args = vec!["sparse-checkout".to_string(), "set".to_string()];
        args.push(if cone { "--cone" } else { "--no-cone" }.to_string());
        args.extend(
            patterns
                .iter()
                .map(|p| p.trim().to_string())
                .filter(|p| !p.is_empty()),
        );
        self.runner.run(&GitCommandSpec::new(&self.root, args))?;
        Ok(())
    }

    pub fn sparse_checkout_add(&self, patterns: &[String]) -> GitResult<()> {
        let mut args = vec!["sparse-checkout".to_string(), "add".to_string()];
        args.extend(
            patterns
                .iter()
                .map(|p| p.trim().to_string())
                .filter(|p| !p.is_empty()),
        );
        self.runner.run(&GitCommandSpec::new(&self.root, args))?;
        Ok(())
    }

    pub fn sparse_checkout_disable(&self) -> GitResult<()> {
        self.runner.run(&GitCommandSpec::new(
            &self.root,
            ["sparse-checkout", "disable"],
        ))?;
        Ok(())
    }
}
