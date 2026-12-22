//! Bundled Tabler/Simple SVG icon catalog and OFL UI font loader for **Pathfinder**.
//!
//! All SVGs are normalized to `currentColor` so GPUI tints them cleanly across
//! Light and Dark themes without per-theme icon duplication.

use gpui_kit::assets::{AllAssets, IconNamed};
use gpui_kit::{App, AssetSource, SharedString};
use std::borrow::Cow;

#[cfg(test)]
#[path = "../tests/unit/assets.rs"]
mod tests;

const ICON_PREFIX: &str = "icons/pf/";

/// Bundled SVG icons normalized to `currentColor`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PathfinderIcon {
    AzureDevOps,
    Bitbucket,
    Branch,
    Cancel,
    Chevron,
    Chip,
    Close,
    Cloud,
    Code,
    CodeFile,
    Command,
    Copy,
    Crab,
    DeviceDesktop,
    Discard,
    ExternalLink,
    Fetch,
    File,
    FileCheck,
    FileTypeBmp,
    FileTypeDoc,
    FileTypeDocx,
    FileTypeJpg,
    FileTypePdf,
    FileTypePng,
    FileTypeRs,
    FileTypeSvg,
    FileTypeXml,
    Folder,
    GitFork,
    GitHub,
    GitLab,
    GitMerge,
    GitPullRequest,
    GitPullRequestClosed,
    Globe,
    ImageFile,
    Info,
    Json,
    List,
    Markdown,
    Merge,
    More,
    Plus,
    Pull,
    Push,
    Rebase,
    Repository,
    Search,
    Settings,
    Star,
    Stash,
    Stop,
    Tag,
    TextFile,
    Toml,
    Warning,
}

impl PathfinderIcon {
    /// Exhaustive list of all bundled Pathfinder SVG icons.
    pub const ALL: [Self; 57] = [
        Self::AzureDevOps,
        Self::Bitbucket,
        Self::Branch,
        Self::Cancel,
        Self::Chevron,
        Self::Chip,
        Self::Close,
        Self::Cloud,
        Self::Code,
        Self::CodeFile,
        Self::Command,
        Self::Copy,
        Self::Crab,
        Self::DeviceDesktop,
        Self::Discard,
        Self::ExternalLink,
        Self::Fetch,
        Self::File,
        Self::FileCheck,
        Self::FileTypeBmp,
        Self::FileTypeDoc,
        Self::FileTypeDocx,
        Self::FileTypeJpg,
        Self::FileTypePdf,
        Self::FileTypePng,
        Self::FileTypeRs,
        Self::FileTypeSvg,
        Self::FileTypeXml,
        Self::Folder,
        Self::GitFork,
        Self::GitHub,
        Self::GitLab,
        Self::GitMerge,
        Self::GitPullRequest,
        Self::GitPullRequestClosed,
        Self::Globe,
        Self::ImageFile,
        Self::Info,
        Self::Json,
        Self::List,
        Self::Markdown,
        Self::Merge,
        Self::More,
        Self::Plus,
        Self::Pull,
        Self::Push,
        Self::Rebase,
        Self::Repository,
        Self::Search,
        Self::Settings,
        Self::Star,
        Self::Stash,
        Self::Stop,
        Self::Tag,
        Self::TextFile,
        Self::Toml,
        Self::Warning,
    ];

    /// File-type icon for a repository-relative path or filename.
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
                "c" | "h" | "cpp" | "hpp" | "cc" | "cs" | "go" | "py" | "js" | "jsx" | "ts" | "tsx"
                | "java" | "kt" | "swift" | "rb" | "php" | "sh" | "bash" | "zsh" | "ps1" | "html"
                | "css" | "scss" | "sql" | "vue" | "svelte",
            ) => Self::CodeFile,
            Some(
                "txt" | "rst" | "adoc" | "yaml" | "yml" | "ini" | "cfg" | "conf" | "csv" | "log"
                | "lock",
            ) => Self::TextFile,
            _ => Self::File,
        }
    }

    /// Hosting provider icon inferred from a remote URL (falls back to `Repository`).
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

    fn slug(self) -> &'static str {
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

    pub fn asset_path(self) -> SharedString {
        format!("{ICON_PREFIX}{}.svg", self.slug()).into()
    }

    fn bytes(self) -> &'static [u8] {
        match self {
            Self::AzureDevOps => include_bytes!("../assets/icons/azure-devops.svg"),
            Self::Bitbucket => include_bytes!("../assets/icons/bitbucket.svg"),
            Self::Branch => include_bytes!("../assets/icons/branch.svg"),
            Self::Cancel => include_bytes!("../assets/icons/cancel.svg"),
            Self::Chevron => include_bytes!("../assets/icons/chevron.svg"),
            Self::Chip => include_bytes!("../assets/icons/chip.svg"),
            Self::Close => include_bytes!("../assets/icons/close.svg"),
            Self::Cloud => include_bytes!("../assets/icons/cloud.svg"),
            Self::Code => include_bytes!("../assets/icons/code.svg"),
            Self::CodeFile => include_bytes!("../assets/icons/code-file.svg"),
            Self::Command => include_bytes!("../assets/icons/command.svg"),
            Self::Copy => include_bytes!("../assets/icons/copy.svg"),
            Self::Crab => include_bytes!("../assets/icons/crab.svg"),
            Self::DeviceDesktop => include_bytes!("../assets/icons/device-desktop.svg"),
            Self::Discard => include_bytes!("../assets/icons/discard.svg"),
            Self::ExternalLink => include_bytes!("../assets/icons/external-link.svg"),
            Self::Fetch => include_bytes!("../assets/icons/fetch.svg"),
            Self::File => include_bytes!("../assets/icons/file.svg"),
            Self::FileCheck => include_bytes!("../assets/icons/file-check.svg"),
            Self::FileTypeBmp => include_bytes!("../assets/icons/file-type-bmp.svg"),
            Self::FileTypeDoc => include_bytes!("../assets/icons/file-type-doc.svg"),
            Self::FileTypeDocx => include_bytes!("../assets/icons/file-type-docx.svg"),
            Self::FileTypeJpg => include_bytes!("../assets/icons/file-type-jpg.svg"),
            Self::FileTypePdf => include_bytes!("../assets/icons/file-type-pdf.svg"),
            Self::FileTypePng => include_bytes!("../assets/icons/file-type-png.svg"),
            Self::FileTypeRs => include_bytes!("../assets/icons/file-type-rs.svg"),
            Self::FileTypeSvg => include_bytes!("../assets/icons/file-type-svg.svg"),
            Self::FileTypeXml => include_bytes!("../assets/icons/file-type-xml.svg"),
            Self::Folder => include_bytes!("../assets/icons/folder.svg"),
            Self::GitFork => include_bytes!("../assets/icons/git-fork.svg"),
            Self::GitHub => include_bytes!("../assets/icons/github.svg"),
            Self::GitLab => include_bytes!("../assets/icons/gitlab.svg"),
            Self::GitMerge => include_bytes!("../assets/icons/git-merge.svg"),
            Self::GitPullRequest => include_bytes!("../assets/icons/git-pull-request.svg"),
            Self::GitPullRequestClosed => {
                include_bytes!("../assets/icons/git-pull-request-closed.svg")
            }
            Self::Globe => include_bytes!("../assets/icons/globe.svg"),
            Self::ImageFile => include_bytes!("../assets/icons/image-file.svg"),
            Self::Info => include_bytes!("../assets/icons/info.svg"),
            Self::Json => include_bytes!("../assets/icons/json.svg"),
            Self::List => include_bytes!("../assets/icons/list.svg"),
            Self::Markdown => include_bytes!("../assets/icons/markdown.svg"),
            Self::Merge => include_bytes!("../assets/icons/merge.svg"),
            Self::More => include_bytes!("../assets/icons/more.svg"),
            Self::Plus => include_bytes!("../assets/icons/plus.svg"),
            Self::Pull => include_bytes!("../assets/icons/pull.svg"),
            Self::Push => include_bytes!("../assets/icons/push.svg"),
            Self::Rebase => include_bytes!("../assets/icons/rebase.svg"),
            Self::Repository => include_bytes!("../assets/icons/repository.svg"),
            Self::Search => include_bytes!("../assets/icons/search.svg"),
            Self::Settings => include_bytes!("../assets/icons/settings.svg"),
            Self::Star => include_bytes!("../assets/icons/star.svg"),
            Self::Stash => include_bytes!("../assets/icons/stash.svg"),
            Self::Stop => include_bytes!("../assets/icons/stop.svg"),
            Self::Tag => include_bytes!("../assets/icons/tag.svg"),
            Self::TextFile => include_bytes!("../assets/icons/text-file.svg"),
            Self::Toml => include_bytes!("../assets/icons/toml.svg"),
            Self::Warning => include_bytes!("../assets/icons/warning.svg"),
        }
    }

    fn from_path(path: &str) -> Option<Self> {
        let rest = path.strip_prefix(ICON_PREFIX)?.strip_suffix(".svg")?;
        Self::ALL.into_iter().find(|icon| icon.slug() == rest)
    }
}

impl IconNamed for PathfinderIcon {
    fn path(self) -> SharedString {
        self.asset_path()
    }
}

/// Polymorphic icon reference supporting both bundled Tabler/Simple SVGs and Lucide fallbacks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnyIcon {
    Pf(PathfinderIcon),
    Kit(gpui_kit::assets::IconName),
}

impl From<PathfinderIcon> for AnyIcon {
    fn from(value: PathfinderIcon) -> Self {
        Self::Pf(value)
    }
}

impl From<gpui_kit::assets::IconName> for AnyIcon {
    fn from(value: gpui_kit::assets::IconName) -> Self {
        Self::Kit(value)
    }
}

impl IconNamed for AnyIcon {
    fn path(self) -> SharedString {
        match self {
            Self::Pf(icon) => icon.path(),
            Self::Kit(icon) => icon.path(),
        }
    }
}

/// Composite GPUI `AssetSource` serving Pathfinder's bundled SVG icons and delegating
/// everything else (such as `gpui-component` built-in Lucide icons) to `AllAssets`.
#[derive(Debug, Clone, Copy, Default)]
pub struct PathfinderAssets;

impl AssetSource for PathfinderAssets {
    fn load(&self, path: &str) -> gpui_kit::Result<Option<Cow<'static, [u8]>>> {
        if let Some(icon) = PathfinderIcon::from_path(path) {
            return Ok(Some(Cow::Borrowed(icon.bytes())));
        }
        AllAssets.load(path)
    }

    fn list(&self, path: &str) -> gpui_kit::Result<Vec<SharedString>> {
        let mut out: Vec<SharedString> = PathfinderIcon::ALL
            .into_iter()
            .map(PathfinderIcon::asset_path)
            .filter(|asset_path| asset_path.starts_with(path))
            .collect();
        if let Ok(mut fallback) = AllAssets.list(path) {
            out.append(&mut fallback);
        }
        Ok(out)
    }
}

/// Registers the bundled OFL desktop typefaces with GPUI's text system at startup.
pub fn register_bundled_fonts(cx: &mut App) {
    let fonts: Vec<Cow<'static, [u8]>> = vec![
        Cow::Borrowed(include_bytes!("../assets/fonts/Inter-Regular.ttf")),
        Cow::Borrowed(include_bytes!("../assets/fonts/Inter-SemiBold.ttf")),
        Cow::Borrowed(include_bytes!("../assets/fonts/SourceSans3-Regular.ttf")),
        Cow::Borrowed(include_bytes!("../assets/fonts/SourceSans3-Semibold.ttf")),
        Cow::Borrowed(include_bytes!("../assets/fonts/Roboto.ttf")),
        Cow::Borrowed(include_bytes!("../assets/fonts/IBMPlexSans.ttf")),
        Cow::Borrowed(include_bytes!("../assets/fonts/NotoSans.ttf")),
        Cow::Borrowed(include_bytes!(
            "../assets/fonts/NotoSansSymbols2-Regular.ttf"
        )),
    ];
    if let Err(err) = cx.text_system().add_fonts(fonts) {
        tracing::warn!(error = %err, "failed to register bundled OFL UI fonts");
    }
}
