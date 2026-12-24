use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
#[schemars(description = "Toolbar section visibility switches configurable via `Configure Toolbar...`.")]
pub struct ToolbarGroupsVisibility {
    #[schemars(description = "Show Pull / Fetch / Sync / Push buttons.")]
    pub sync: bool,

    #[schemars(description = "Show Commit / Stage / Index Editor / Unstage / Discard buttons.")]
    pub commit: bool,

    #[schemars(description = "Show Save Stash / Apply Stash buttons.")]
    pub stash: bool,

    #[schemars(description = "Show Log / Blame / Investigate / Conflicts buttons.")]
    pub inspect: bool,

    #[schemars(description = "Show Git-Flow / Branch / Merge / Rebase / Refresh buttons.")]
    pub branch: bool,

    #[schemars(
        description = "Show right-side perspective switcher buttons (Working Tree / Review / Workflow / Log Graph / Agents)."
    )]
    pub perspectives: bool,
}

impl Default for ToolbarGroupsVisibility {
    fn default() -> Self {
        Self { sync: true, commit: true, stash: true, inspect: true, branch: true, perspectives: true }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
#[schemars(description = "Per-button toolbar visibility switches configurable via `Configure Toolbar...`.")]
pub struct ToolbarButtonsVisibility {
    #[schemars(description = "Show Pull button in the Sync group (Fetch actions live in Pull's dropdown menu).")]
    pub pull: bool,

    #[schemars(
        description = "Legacy setting retained for config compatibility; Fetch lives inside the `Pull` dropdown."
    )]
    pub fetch: bool,

    #[schemars(description = "Show Sync button in the Sync group.")]
    pub sync: bool,

    #[schemars(description = "Show Push button in the Sync group.")]
    pub push: bool,

    #[schemars(description = "Show Commit button in the Commit group.")]
    pub commit: bool,

    #[schemars(description = "Show Stage button in the Commit group.")]
    pub stage: bool,

    #[schemars(description = "Show Index Editor button in the Commit group.")]
    pub index_editor: bool,

    #[schemars(description = "Show Unstage button in the Commit group.")]
    pub unstage: bool,

    #[schemars(description = "Show Discard button in the Commit group.")]
    pub discard: bool,

    #[schemars(description = "Show Save Stash button in the Stash group.")]
    pub save_stash: bool,

    #[schemars(description = "Show Apply Stash button in the Stash group.")]
    pub apply_stash: bool,

    #[schemars(description = "Show Log button in the Inspect group (opt-in; off by default).")]
    pub log: bool,

    #[schemars(description = "Show Blame button in the Inspect group (on by default).")]
    pub blame: bool,

    #[schemars(description = "Show Search / Grep button in the Inspect group (opt-in; off by default).")]
    pub investigate: bool,

    #[schemars(description = "Show Conflicts button in the Inspect group (opt-in; off by default).")]
    pub conflicts: bool,

    #[schemars(description = "Show Git-Flow button in the Branch group.")]
    pub git_flow: bool,

    #[schemars(description = "Show Branch button in the Branch group.")]
    pub branch: bool,

    #[schemars(description = "Show Merge button in the Branch group.")]
    pub merge: bool,

    #[schemars(description = "Show Rebase button in the Branch group.")]
    pub rebase: bool,

    #[schemars(description = "Show Refresh button in the Branch group.")]
    pub refresh: bool,

    #[schemars(description = "Show Working Tree button in the Perspectives group.")]
    pub working_tree: bool,

    #[schemars(description = "Show Review button in the Perspectives group.")]
    pub review: bool,

    #[schemars(description = "Show Workflow button in the Perspectives group.")]
    pub workflow: bool,

    #[schemars(description = "Show Log Graph button in the Perspectives group.")]
    pub log_graph: bool,
    #[schemars(description = "Show Agents in the Perspectives group.")]
    pub agents: bool,
}

impl Default for ToolbarButtonsVisibility {
    fn default() -> Self {
        Self {
            pull: true,
            fetch: false,
            sync: true,
            push: true,
            commit: true,
            stage: true,
            index_editor: true,
            unstage: true,
            discard: true,
            save_stash: true,
            apply_stash: true,
            log: false,
            blame: true,
            investigate: false,
            conflicts: false,
            git_flow: true,
            branch: true,
            merge: false,
            rebase: false,
            refresh: true,
            working_tree: true,
            review: true,
            workflow: true,
            log_graph: true,
            agents: true,
        }
    }
}

impl ToolbarButtonsVisibility {
    pub fn compact_preset() -> Self {
        Self {
            commit: false,
            index_editor: false,
            apply_stash: false,
            log: true,
            blame: false,
            git_flow: false,
            branch: false,
            refresh: false,
            ..Self::default()
        }
    }
}
