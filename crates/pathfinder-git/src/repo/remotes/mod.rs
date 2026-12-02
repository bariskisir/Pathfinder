mod transfer;

use crate::error::GitResult;
use crate::repo::{GitRepository, RemoteInfo};
use crate::runner::GitCommandSpec;

impl GitRepository {
    pub fn list_remotes(&self) -> GitResult<Vec<RemoteInfo>> {
        let out = self
            .runner
            .run(&GitCommandSpec::new(&self.root, ["remote", "-v"]).silent())?;
        let mut map: std::collections::BTreeMap<String, (String, String)> =
            std::collections::BTreeMap::new();
        for line in out.stdout_lossy().lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 3 {
                let entry = map
                    .entry(parts[0].to_string())
                    .or_insert_with(|| (String::new(), String::new()));
                if parts[2] == "(fetch)" {
                    entry.0 = parts[1].to_string();
                } else if parts[2] == "(push)" {
                    entry.1 = parts[1].to_string();
                }
            }
        }
        Ok(map
            .into_iter()
            .map(|(name, (fetch_url, push_url))| RemoteInfo {
                name,
                fetch_url,
                push_url,
            })
            .collect())
    }

    pub fn add_remote(&self, name: &str, url: &str) -> GitResult<()> {
        self.add_remote_full(name, url, None)
    }

    /// Adds a remote with a Fetch URL and an optional distinct Push URL.
    pub fn add_remote_full(
        &self,
        name: &str,
        fetch_url: &str,
        push_url: Option<&str>,
    ) -> GitResult<()> {
        let name = name.trim();
        let fetch_url = fetch_url.trim();
        if name.is_empty() || fetch_url.is_empty() {
            return Err(crate::error::GitError::InvalidInput(
                "remote name and URL cannot be empty".to_string(),
            ));
        }
        self.runner.run(&GitCommandSpec::new(
            &self.root,
            ["remote", "add", name, fetch_url],
        ))?;
        if let Some(push) = push_url
            .map(str::trim)
            .filter(|s| !s.is_empty() && *s != fetch_url)
        {
            self.set_remote_url(name, push, true)?;
        }
        Ok(())
    }

    /// Updates an existing remote's name, Fetch URL, and optional distinct Push URL.
    pub fn update_remote(
        &self,
        old_name: &str,
        new_name: &str,
        fetch_url: &str,
        push_url: Option<&str>,
    ) -> GitResult<()> {
        let old_name = old_name.trim();
        let new_name = new_name.trim();
        let fetch_url = fetch_url.trim();
        if old_name.is_empty() || new_name.is_empty() || fetch_url.is_empty() {
            return Err(crate::error::GitError::InvalidInput(
                "remote name and URL cannot be empty".to_string(),
            ));
        }
        if old_name != new_name {
            self.rename_remote(old_name, new_name)?;
        }
        self.set_remote_url(new_name, fetch_url, false)?;
        let push_trimmed = push_url.map(str::trim).unwrap_or("");
        if !push_trimmed.is_empty() && push_trimmed != fetch_url {
            self.set_remote_url(new_name, push_trimmed, true)?;
        } else {
            // Reset explicit pushurl override if user cleared it or matched fetch URL.
            let _ = self.runner.run_raw(
                &GitCommandSpec::new(
                    &self.root,
                    [
                        "config",
                        "--local",
                        "--unset-all",
                        &format!("remote.{new_name}.pushurl"),
                    ],
                )
                .silent(),
            );
        }
        Ok(())
    }

    /// Tests connectivity to a remote URL via `git ls-remote --heads <url>` and
    /// returns the number of advertised branch heads on success.
    pub fn test_remote_connection(&self, url: &str) -> GitResult<usize> {
        let trimmed = url.trim();
        if trimmed.is_empty() {
            return Err(crate::error::GitError::InvalidInput(
                "remote URL cannot be empty".to_string(),
            ));
        }
        let out = self.runner.run(&GitCommandSpec::new(
            &self.root,
            ["ls-remote", "--heads", trimmed],
        ))?;
        let count = out
            .stdout_lossy()
            .lines()
            .filter(|l| !l.trim().is_empty())
            .count();
        Ok(count)
    }

    pub fn set_remote_url(&self, name: &str, url: &str, push_only: bool) -> GitResult<()> {
        let mut args = vec!["remote".to_string(), "set-url".to_string()];
        if push_only {
            args.push("--push".to_string());
        }
        args.push(name.to_string());
        args.push(url.to_string());
        self.runner.run(&GitCommandSpec::new(&self.root, args))?;
        Ok(())
    }

    pub fn rename_remote(&self, old_name: &str, new_name: &str) -> GitResult<()> {
        self.runner.run(&GitCommandSpec::new(
            &self.root,
            ["remote", "rename", old_name, new_name],
        ))?;
        Ok(())
    }

    pub fn remove_remote(&self, name: &str) -> GitResult<()> {
        self.runner
            .run(&GitCommandSpec::new(&self.root, ["remote", "remove", name]))?;
        Ok(())
    }
}
