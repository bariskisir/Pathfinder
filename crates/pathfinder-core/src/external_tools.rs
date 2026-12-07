use schemars::JsonSchema;
use serde::Deserialize;
use serde::Serialize;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ExternalTool {
    pub name: String,
    pub command: String,
    pub arguments: Vec<String>,
    #[serde(default)]
    pub working_dir_template: String,
}

impl ExternalTool {
    pub fn defaults() -> Vec<Self> {
        #[cfg(target_os = "windows")]
        let (folder_cmd, editor_cmd) = ("explorer", "notepad");
        #[cfg(target_os = "macos")]
        let (folder_cmd, editor_cmd) = ("open", "open");
        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        let (folder_cmd, editor_cmd) = ("xdg-open", "xdg-open");

        vec![
            Self {
                name: "Open Repository Folder".to_string(),
                command: folder_cmd.to_string(),
                arguments: vec!["${repoPath}".to_string()],
                working_dir_template: "${repoPath}".to_string(),
            },
            Self {
                name: "Open Selected File in Default Editor".to_string(),
                command: editor_cmd.to_string(),
                arguments: vec!["${filePath}".to_string()],
                working_dir_template: "${repoPath}".to_string(),
            },
        ]
    }

    pub fn resolve_arguments(&self, ctx: &ToolContext<'_>) -> Vec<String> {
        self.arguments
            .iter()
            .map(|arg| expand_template(arg, ctx))
            .collect()
    }

    pub fn resolve_working_dir(&self, ctx: &ToolContext<'_>) -> PathBuf {
        if self.working_dir_template.trim().is_empty() {
            ctx.repo_path.to_path_buf()
        } else {
            PathBuf::from(expand_template(&self.working_dir_template, ctx))
        }
    }

    pub fn launch(&self, ctx: &ToolContext<'_>) -> std::io::Result<()> {
        let args = self.resolve_arguments(ctx);
        let cwd = self.resolve_working_dir(ctx);
        Command::new(&self.command)
            .args(args)
            .current_dir(cwd)
            .spawn()?;
        Ok(())
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ToolContext<'a> {
    pub repo_path: &'a Path,
    pub file_path: Option<&'a Path>,
    pub rel_file_path: Option<&'a str>,
    pub branch: Option<&'a str>,
    pub commit_hash: Option<&'a str>,
}

/// Expands repository and file placeholders in external tool templates.
pub fn expand_template(template: &str, ctx: &ToolContext<'_>) -> String {
    let repo_str = ctx.repo_path.to_string_lossy();
    let file_str = ctx
        .file_path
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();
    let rel_str = ctx.rel_file_path.unwrap_or_default();
    let branch_str = ctx.branch.unwrap_or_default();
    let hash_str = ctx.commit_hash.unwrap_or_default();

    template
        .replace("${repoPath}", &repo_str)
        .replace("${filePath}", &file_str)
        .replace("${relFilePath}", rel_str)
        .replace("${branch}", branch_str)
        .replace("${commitHash}", hash_str)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn template_expansion_replaces_all_placeholders() {
        let repo = Path::new("/workspace/pathfinder");
        let file = Path::new("/workspace/pathfinder/src/main.rs");
        let ctx = ToolContext {
            repo_path: repo,
            file_path: Some(file),
            rel_file_path: Some("src/main.rs"),
            branch: Some("main"),
            commit_hash: Some("82be100"),
        };

        let expanded = expand_template(
            "repo=${repoPath} file=${filePath} rel=${relFilePath} br=${branch} sha=${commitHash}",
            &ctx,
        );
        assert_eq!(
            expanded,
            "repo=/workspace/pathfinder file=/workspace/pathfinder/src/main.rs rel=src/main.rs br=main sha=82be100"
        );
    }

    #[test]
    fn default_tools_resolve_paths_cleanly() {
        let repo = Path::new("/tmp/demo");
        let file = Path::new("/tmp/demo/README.md");
        let ctx = ToolContext {
            repo_path: repo,
            file_path: Some(file),
            rel_file_path: Some("README.md"),
            branch: Some("master"),
            commit_hash: None,
        };
        let tools = ExternalTool::defaults();
        assert_eq!(tools[0].resolve_arguments(&ctx), vec!["/tmp/demo"]);
        assert_eq!(
            tools[1].resolve_arguments(&ctx),
            vec!["/tmp/demo/README.md"]
        );
        assert_eq!(
            tools[0].resolve_working_dir(&ctx),
            PathBuf::from("/tmp/demo")
        );
    }
}
