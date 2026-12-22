use pathfinder_core::{ExternalTool, ToolContext, expand_template};
use pretty_assertions::assert_eq;
use std::path::{Path, PathBuf};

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
