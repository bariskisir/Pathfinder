use crate::git::error::GitResult;
use crate::git::repo::{GitRepository, TagInfo};
use crate::git::runner::GitCommandSpec;

impl GitRepository {
    pub fn list_tags(&self) -> GitResult<Vec<TagInfo>> {
        let fmt = "%(refname:short)\x1f%(objecttype)\x1f%(objectname:short)\x1f%(*objectname:short)\x1f%(contents:subject)\x1f%(creatordate:short)\x1f%(refname)\x1f%(creatordate:unix)\x1e";
        let out = self.runner.run(
            &GitCommandSpec::new(
                &self.root,
                [
                    "--no-optional-locks",
                    "for-each-ref",
                    "--sort=-creatordate",
                    &format!("--format={fmt}"),
                    "refs/tags",
                ],
            )
            .silent(),
        )?;
        let raw = out.stdout_lossy();
        let mut tags = Vec::new();
        for rec in raw.split('\x1e') {
            let trimmed = rec.trim_matches(|c| c == '\n' || c == '\r');
            if trimmed.is_empty() {
                continue;
            }
            let f: Vec<&str> = trimmed.split('\x1f').collect();
            if f.len() < 8 {
                continue;
            }
            let is_annotated = f[1] == "tag";
            let target_hash = if !f[3].is_empty() { f[3] } else { f[2] }.to_string();
            let creator_timestamp = f[7].trim().parse::<i64>().unwrap_or(0);
            tags.push(TagInfo {
                name: f[0].to_string(),
                full_ref: f[6].to_string(),
                target_hash,
                is_annotated,
                message: f[4].to_string(),
                tagger_date: f[5].to_string(),
                creator_timestamp,
            });
        }
        tags.sort_by(|a, b| {
            b.creator_timestamp
                .cmp(&a.creator_timestamp)
                .then_with(|| b.tagger_date.cmp(&a.tagger_date))
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
                .then_with(|| a.name.cmp(&b.name))
        });
        Ok(tags)
    }

    pub fn create_tag(&self, name: &str, target: Option<&str>, annotated_message: Option<&str>) -> GitResult<()> {
        self.create_tag_with_sign(name, target, annotated_message, false)
    }

    pub fn create_tag_with_sign(
        &self,
        name: &str,
        target: Option<&str>,
        annotated_message: Option<&str>,
        gpg_sign: bool,
    ) -> GitResult<()> {
        let mut args = vec!["tag".to_string()];
        if gpg_sign {
            args.push("-s".to_string());
            args.push(name.to_string());
            args.push("-m".to_string());
            args.push(annotated_message.unwrap_or(name).to_string());
        } else if let Some(msg) = annotated_message {
            args.push("-a".to_string());
            args.push(name.to_string());
            args.push("-m".to_string());
            args.push(msg.to_string());
        } else {
            args.push(name.to_string());
        }
        if let Some(t) = target
            && !t.trim().is_empty()
        {
            args.push(t.trim().to_string());
        }
        self.runner.run(&GitCommandSpec::new(&self.root, args))?;
        Ok(())
    }

    pub fn push_tag(&self, remote: &str, tag_name: &str) -> GitResult<()> {
        self.runner.run(&GitCommandSpec::new(&self.root, ["push", remote, &format!("refs/tags/{tag_name}")]))?;
        Ok(())
    }

    pub fn delete_tag(&self, name: &str) -> GitResult<()> {
        self.runner.run(&GitCommandSpec::new(&self.root, ["tag", "-d", name]))?;
        Ok(())
    }

    pub fn delete_remote_tag(&self, remote: &str, name: &str) -> GitResult<()> {
        self.runner
            .run(&GitCommandSpec::new(&self.root, ["push", remote, "--delete", &format!("refs/tags/{name}")]))?;
        Ok(())
    }
}
