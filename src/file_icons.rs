use super::*;

impl PathfinderIcon {
    pub fn for_file(path: &str) -> Self {
        if path.ends_with(['/', '\\']) {
            return Self::Folder;
        }
        let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
        let ext = name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase());
        match ext.as_deref() {
            Some("rs") => Self::FileTypeRs,
            Some("toml") => Self::Toml,
            Some("json" | "jsonc") => Self::Json,
            Some("md" | "mdx") => Self::Markdown,
            Some("xml" | "plist" | "xaml") => Self::FileTypeXml,
            Some("bmp") => Self::FileTypeBmp,
            Some("jpg" | "jpeg") => Self::FileTypeJpg,
            Some("pdf") => Self::FileTypePdf,
            Some("png") => Self::FileTypePng,
            Some("svg") => Self::FileTypeSvg,
            Some("doc") => Self::FileTypeDoc,
            Some("docx") => Self::FileTypeDocx,
            Some("gif" | "webp" | "ico" | "tif" | "tiff" | "avif") => Self::ImageFile,
            Some(
                "c" | "h" | "cpp" | "hpp" | "cc" | "cs" | "go" | "py" | "js" | "jsx" | "ts" | "tsx" | "java"
                | "kt" | "swift" | "rb" | "php" | "sh" | "bash" | "zsh" | "ps1" | "html" | "css" | "scss" | "sql"
                | "vue" | "svelte",
            ) => Self::CodeFile,
            Some("txt" | "rst" | "adoc" | "yaml" | "yml" | "ini" | "cfg" | "conf" | "csv" | "log" | "lock") => {
                Self::TextFile
            }
            _ => Self::File,
        }
    }

    pub fn for_remote_url(url: Option<&str>) -> Self {
        let Some(url) = url else {
            return Self::Repository;
        };
        let lower = url.to_ascii_lowercase();
        if lower.contains("github") {
            Self::GitHub
        } else if lower.contains("gitlab") {
            Self::GitLab
        } else if lower.contains("bitbucket") {
            Self::Bitbucket
        } else if lower.contains("dev.azure.com") || lower.contains("visualstudio.com") {
            Self::AzureDevOps
        } else {
            Self::Repository
        }
    }
}

impl PathfinderIcon {
    pub(super) fn slug(self) -> &'static str {
        match self {
            Self::AzureDevOps => "azure-devops",
            Self::Bitbucket => "bitbucket",
            Self::Branch => "branch",
            Self::Cancel => "cancel",
            Self::Chevron => "chevron",
            Self::Chip => "chip",
            Self::Close => "close",
            Self::Cloud => "cloud",
            Self::Code => "code",
            Self::CodeFile => "code-file",
            Self::Command => "command",
            Self::Copy => "copy",
            Self::Crab => "crab",
            Self::DeviceDesktop => "device-desktop",
            Self::Discard => "discard",
            Self::ExternalLink => "external-link",
            Self::Fetch => "fetch",
            Self::File => "file",
            Self::FileCheck => "file-check",
            Self::FileTypeBmp => "file-type-bmp",
            Self::FileTypeDoc => "file-type-doc",
            Self::FileTypeDocx => "file-type-docx",
            Self::FileTypeJpg => "file-type-jpg",
            Self::FileTypePdf => "file-type-pdf",
            Self::FileTypePng => "file-type-png",
            Self::FileTypeRs => "file-type-rs",
            Self::FileTypeSvg => "file-type-svg",
            Self::FileTypeXml => "file-type-xml",
            Self::Folder => "folder",
            Self::GitFork => "git-fork",
            Self::GitHub => "github",
            Self::GitLab => "gitlab",
            Self::GitMerge => "git-merge",
            Self::GitPullRequest => "git-pull-request",
            Self::GitPullRequestClosed => "git-pull-request-closed",
            Self::Globe => "globe",
            Self::ImageFile => "image-file",
            Self::Info => "info",
            Self::Json => "json",
            Self::List => "list",
            Self::Markdown => "markdown",
            Self::Merge => "merge",
            Self::More => "more",
            Self::Plus => "plus",
            Self::Pull => "pull",
            Self::Push => "push",
            Self::Rebase => "rebase",
            Self::Repository => "repository",
            Self::Search => "search",
            Self::Settings => "settings",
            Self::Star => "star",
            Self::Stash => "stash",
            Self::Stop => "stop",
            Self::Tag => "tag",
            Self::TextFile => "text-file",
            Self::Toml => "toml",
            Self::Warning => "warning",
        }
    }
}
