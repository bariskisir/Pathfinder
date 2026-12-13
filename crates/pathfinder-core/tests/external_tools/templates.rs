use pathfinder_core::ExternalTool;
use pathfinder_core::ToolContext;
use pathfinder_core::expand_template;
use pretty_assertions::assert_eq;
use std::path::Path;
use std::path::PathBuf;

#[test]
fn expand_template_replaces_every_supported_placeholder() {
    let repo = Path::new("/workspace/pathfinder");
    let file = Path::new("/workspace/pathfinder/src/main.rs");
    let ctx = ToolContext {
        repo_path: repo,
        file_path: Some(file),
        rel_file_path: Some("src/main.rs"),
        branch: Some("feature/telemetry"),
        commit_hash: Some("abc1234"),
    };

    assert_eq!(
        expand_template(
            "${repoPath}|${filePath}|${relFilePath}|${branch}|${commitHash}",
            &ctx
        ),
        "/workspace/pathfinder|/workspace/pathfinder/src/main.rs|src/main.rs|feature/telemetry|abc1234"
    );
}

#[test]
fn missing_optional_context_expands_to_empty_strings() {
    let repo = Path::new("/workspace/pathfinder");
    let ctx = ToolContext {
        repo_path: repo,
        file_path: None,
        rel_file_path: None,
        branch: None,
        commit_hash: None,
    };

    assert_eq!(
        expand_template(
            "[${filePath}][${relFilePath}][${branch}][${commitHash}]",
            &ctx
        ),
        "[][][][]"
    );
}

#[test]
fn default_tools_resolve_arguments_and_working_directories() {
    let repo = Path::new("/workspace/pathfinder");
    let file = Path::new("/workspace/pathfinder/README.md");
    let ctx = ToolContext {
        repo_path: repo,
        file_path: Some(file),
        rel_file_path: Some("README.md"),
        branch: Some("main"),
        commit_hash: None,
    };

    let tools = ExternalTool::defaults();

    assert_eq!(tools.len(), 2);
    assert_eq!(
        tools[0].resolve_arguments(&ctx),
        vec!["/workspace/pathfinder"]
    );
    assert_eq!(
        tools[1].resolve_arguments(&ctx),
        vec!["/workspace/pathfinder/README.md"]
    );
    assert_eq!(
        tools[0].resolve_working_dir(&ctx),
        PathBuf::from("/workspace/pathfinder")
    );
    assert_eq!(
        tools[1].resolve_working_dir(&ctx),
        PathBuf::from("/workspace/pathfinder")
    );
}

#[test]
fn empty_working_dir_template_falls_back_to_repository_root() {
    let repo = Path::new("/workspace/pathfinder");
    let ctx = ToolContext {
        repo_path: repo,
        file_path: None,
        rel_file_path: None,
        branch: None,
        commit_hash: None,
    };
    let tool = ExternalTool {
        name: "Test Tool".to_string(),
        command: "true".to_string(),
        arguments: vec![
            "--repo".to_string(),
            "${repoPath}".to_string(),
            "${relFilePath}".to_string(),
        ],
        working_dir_template: "   ".to_string(),
    };

    assert_eq!(tool.resolve_working_dir(&ctx), repo.to_path_buf());
    assert_eq!(
        tool.resolve_arguments(&ctx),
        vec!["--repo", "/workspace/pathfinder", ""]
    );
}
