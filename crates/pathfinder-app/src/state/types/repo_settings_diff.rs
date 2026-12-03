use super::RepoSettingsDraft;

fn push_str(out: &mut Vec<(&'static str, Option<String>)>, k: &'static str, cur: &str, old: &str) {
    if cur != old {
        let trimmed = cur.trim();
        out.push((k, (!trimmed.is_empty()).then(|| trimmed.to_string())));
    }
}

fn push_bool(out: &mut Vec<(&'static str, Option<String>)>, k: &'static str, cur: bool, old: bool) {
    if cur != old {
        out.push((k, Some(if cur { "true" } else { "false" }.to_string())));
    }
}

impl RepoSettingsDraft {
    /// Computes local `.git/config` updates (`Some(val)` = set, `None` = unset) relative to `base`.
    pub fn diff_updates(&self, base: &Self) -> Vec<(&'static str, Option<String>)> {
        let mut out = Vec::new();
        push_str(&mut out, "user.name", &self.user_name, &base.user_name);
        push_str(&mut out, "user.email", &self.user_email, &base.user_email);
        push_bool(&mut out, "pull.rebase", self.pull_rebase, base.pull_rebase);
        push_bool(&mut out, "fetch.prune", self.fetch_prune, base.fetch_prune);
        if self.fetch_recurse_submodules_always != base.fetch_recurse_submodules_always {
            let v = if self.fetch_recurse_submodules_always {
                "yes"
            } else {
                "on-demand"
            };
            out.push(("fetch.recurseSubmodules", Some(v.to_string())));
        }
        push_bool(
            &mut out,
            "submodule.recurse",
            self.update_registered_submodules,
            base.update_registered_submodules,
        );
        push_bool(
            &mut out,
            "pathfinder.submodule.initializeNew",
            self.initialize_new_submodules,
            base.initialize_new_submodules,
        );
        push_str(
            &mut out,
            "push.recurseSubmodules",
            &self.push_submodules,
            &base.push_submodules,
        );
        push_str(
            &mut out,
            "credential.helper",
            &self.credential_helper,
            &base.credential_helper,
        );
        push_bool(
            &mut out,
            "credential.useHttpPath",
            self.credential_use_http_path,
            base.credential_use_http_path,
        );
        push_bool(
            &mut out,
            "commit.gpgSign",
            self.commit_gpg_sign,
            base.commit_gpg_sign,
        );
        push_str(&mut out, "gpg.format", &self.gpg_format, &base.gpg_format);
        push_str(
            &mut out,
            "user.signingKey",
            &self.signing_key,
            &base.signing_key,
        );
        push_str(
            &mut out,
            "gpg.program",
            &self.gpg_program,
            &base.gpg_program,
        );
        push_str(
            &mut out,
            "gui.encoding",
            &self.text_encoding,
            &base.text_encoding,
        );
        push_str(
            &mut out,
            "core.autocrlf",
            &self.core_autocrlf,
            &base.core_autocrlf,
        );
        push_str(
            &mut out,
            "pathfinder.tagGrouping.groupPatterns",
            &self.tag_group_patterns,
            &base.tag_group_patterns,
        );
        push_str(
            &mut out,
            "pathfinder.tagGrouping.singlePatterns",
            &self.tag_single_patterns,
            &base.tag_single_patterns,
        );
        out
    }
}
