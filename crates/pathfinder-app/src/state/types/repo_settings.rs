use pathfinder_git::ConfigEntry;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RepoSettingsTab {
    #[default]
    User,
    FetchPull,
    Push,
    Credentials,
    Signing,
    Encoding,
    TagGrouping,
    RawConfig,
}

impl RepoSettingsTab {
    pub const ALL: [RepoSettingsTab; 8] = [
        Self::User,
        Self::FetchPull,
        Self::Push,
        Self::Credentials,
        Self::Signing,
        Self::Encoding,
        Self::TagGrouping,
        Self::RawConfig,
    ];

    pub fn i18n_key(self) -> &'static str {
        match self {
            Self::User => "repo_settings.tab_user",
            Self::FetchPull => "repo_settings.tab_fetch_pull",
            Self::Push => "repo_settings.tab_push",
            Self::Credentials => "repo_settings.tab_credentials",
            Self::Signing => "repo_settings.tab_signing",
            Self::Encoding => "repo_settings.tab_encoding",
            Self::TagGrouping => "repo_settings.tab_tag_grouping",
            Self::RawConfig => "repo_settings.tab_git_config",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RepoSettingsDraft {
    pub user_name: String,
    pub user_email: String,
    pub pull_rebase: bool,
    pub fetch_prune: bool,
    pub fetch_recurse_submodules_always: bool,
    pub update_registered_submodules: bool,
    pub initialize_new_submodules: bool,
    pub push_submodules: String,
    pub credential_helper: String,
    pub credential_use_http_path: bool,
    pub commit_gpg_sign: bool,
    pub gpg_format: String,
    pub signing_key: String,
    pub gpg_program: String,
    pub text_encoding: String,
    pub core_autocrlf: String,
    pub tag_group_patterns: String,
    pub tag_single_patterns: String,
}

fn find_cfg(entries: &[ConfigEntry], key: &str) -> Option<String> {
    entries
        .iter()
        .rev()
        .find(|e| e.key.eq_ignore_ascii_case(key))
        .map(|e| e.value.clone())
}

fn cfg_bool(entries: &[ConfigEntry], key: &str, default: bool) -> bool {
    match find_cfg(entries, key).as_deref() {
        Some(v) if v.eq_ignore_ascii_case("true") || v == "1" || v.eq_ignore_ascii_case("yes") => {
            true
        }
        Some(v) if v.eq_ignore_ascii_case("false") || v == "0" || v.eq_ignore_ascii_case("no") => {
            false
        }
        _ => default,
    }
}

impl RepoSettingsDraft {
    pub fn from_entries(
        entries: &[ConfigEntry],
        effective_name: Option<String>,
        effective_email: Option<String>,
    ) -> Self {
        let pull_rebase = matches!(
            find_cfg(entries, "pull.rebase")
                .as_deref()
                .map(str::to_lowercase)
                .as_deref(),
            Some("true" | "merges" | "interactive")
        );
        let fetch_recurse = find_cfg(entries, "fetch.recurseSubmodules")
            .is_some_and(|v| v.eq_ignore_ascii_case("yes") || v.eq_ignore_ascii_case("true"));
        let push_submodules = match find_cfg(entries, "push.recurseSubmodules")
            .unwrap_or_else(|| "check".to_string())
            .to_lowercase()
            .as_str()
        {
            "no" | "false" => "no",
            "on-demand" | "demand" => "on-demand",
            _ => "check",
        }
        .to_string();
        Self {
            user_name: find_cfg(entries, "user.name")
                .or(effective_name)
                .unwrap_or_default(),
            user_email: find_cfg(entries, "user.email")
                .or(effective_email)
                .unwrap_or_default(),
            pull_rebase,
            fetch_prune: cfg_bool(entries, "fetch.prune", true),
            fetch_recurse_submodules_always: fetch_recurse,
            update_registered_submodules: cfg_bool(entries, "submodule.recurse", true),
            initialize_new_submodules: cfg_bool(
                entries,
                "pathfinder.submodule.initializeNew",
                true,
            ),
            push_submodules,
            credential_helper: find_cfg(entries, "credential.helper").unwrap_or_default(),
            credential_use_http_path: cfg_bool(entries, "credential.useHttpPath", false),
            commit_gpg_sign: cfg_bool(entries, "commit.gpgSign", false),
            gpg_format: find_cfg(entries, "gpg.format").unwrap_or_else(|| "openpgp".to_string()),
            signing_key: find_cfg(entries, "user.signingKey").unwrap_or_default(),
            gpg_program: find_cfg(entries, "gpg.program").unwrap_or_default(),
            text_encoding: find_cfg(entries, "gui.encoding").unwrap_or_else(|| "UTF-8".to_string()),
            core_autocrlf: find_cfg(entries, "core.autocrlf").unwrap_or_default(),
            tag_group_patterns: find_cfg(entries, "pathfinder.tagGrouping.groupPatterns")
                .unwrap_or_default(),
            tag_single_patterns: find_cfg(entries, "pathfinder.tagGrouping.singlePatterns")
                .unwrap_or_default(),
        }
    }
}
