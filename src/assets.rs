use gpui_kit::assets::{AllAssets, IconNamed};
use gpui_kit::{AssetSource, SharedString};
use std::borrow::Cow;

#[cfg(test)]
#[path = "../tests/app/unit/assets.rs"]
mod tests;

const ICON_PREFIX: &str = "icons/pf/";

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

    pub fn asset_path(self) -> SharedString {
        format!("{ICON_PREFIX}{}.svg", self.slug()).into()
    }

    fn bytes(self) -> &'static [u8] {
        match self {
            Self::AzureDevOps => include_bytes!("../assets/icons/providers/azure-devops.svg"),
            Self::Bitbucket => include_bytes!("../assets/icons/providers/bitbucket.svg"),
            Self::Branch => include_bytes!("../assets/icons/history/branch.svg"),
            Self::Cancel => include_bytes!("../assets/icons/actions/cancel.svg"),
            Self::Chevron => include_bytes!("../assets/icons/controls/chevron.svg"),
            Self::Chip => include_bytes!("../assets/icons/controls/chip.svg"),
            Self::Close => include_bytes!("../assets/icons/actions/close.svg"),
            Self::Cloud => include_bytes!("../assets/icons/providers/cloud.svg"),
            Self::Code => include_bytes!("../assets/icons/files/code.svg"),
            Self::CodeFile => include_bytes!("../assets/icons/files/code-file.svg"),
            Self::Command => include_bytes!("../assets/icons/controls/command.svg"),
            Self::Copy => include_bytes!("../assets/icons/actions/copy.svg"),
            Self::Crab => include_bytes!("../assets/icons/files/crab.svg"),
            Self::DeviceDesktop => include_bytes!("../assets/icons/controls/device-desktop.svg"),
            Self::Discard => include_bytes!("../assets/icons/actions/discard.svg"),
            Self::ExternalLink => include_bytes!("../assets/icons/providers/external-link.svg"),
            Self::Fetch => include_bytes!("../assets/icons/actions/fetch.svg"),
            Self::File => include_bytes!("../assets/icons/files/file.svg"),
            Self::FileCheck => include_bytes!("../assets/icons/files/file-check.svg"),
            Self::FileTypeBmp => include_bytes!("../assets/icons/types/file-type-bmp.svg"),
            Self::FileTypeDoc => include_bytes!("../assets/icons/types/file-type-doc.svg"),
            Self::FileTypeDocx => include_bytes!("../assets/icons/types/file-type-docx.svg"),
            Self::FileTypeJpg => include_bytes!("../assets/icons/types/file-type-jpg.svg"),
            Self::FileTypePdf => include_bytes!("../assets/icons/types/file-type-pdf.svg"),
            Self::FileTypePng => include_bytes!("../assets/icons/types/file-type-png.svg"),
            Self::FileTypeRs => include_bytes!("../assets/icons/types/file-type-rs.svg"),
            Self::FileTypeSvg => include_bytes!("../assets/icons/types/file-type-svg.svg"),
            Self::FileTypeXml => include_bytes!("../assets/icons/types/file-type-xml.svg"),
            Self::Folder => include_bytes!("../assets/icons/files/folder.svg"),
            Self::GitFork => include_bytes!("../assets/icons/history/git-fork.svg"),
            Self::GitHub => include_bytes!("../assets/icons/providers/github.svg"),
            Self::GitLab => include_bytes!("../assets/icons/providers/gitlab.svg"),
            Self::GitMerge => include_bytes!("../assets/icons/history/git-merge.svg"),
            Self::GitPullRequest => include_bytes!("../assets/icons/history/git-pull-request.svg"),
            Self::GitPullRequestClosed => {
                include_bytes!("../assets/icons/history/git-pull-request-closed.svg")
            }
            Self::Globe => include_bytes!("../assets/icons/providers/globe.svg"),
            Self::ImageFile => include_bytes!("../assets/icons/files/image-file.svg"),
            Self::Info => include_bytes!("../assets/icons/controls/info.svg"),
            Self::Json => include_bytes!("../assets/icons/config/json.svg"),
            Self::List => include_bytes!("../assets/icons/controls/list.svg"),
            Self::Markdown => include_bytes!("../assets/icons/files/markdown.svg"),
            Self::Merge => include_bytes!("../assets/icons/history/merge.svg"),
            Self::More => include_bytes!("../assets/icons/controls/more.svg"),
            Self::Plus => include_bytes!("../assets/icons/actions/plus.svg"),
            Self::Pull => include_bytes!("../assets/icons/actions/pull.svg"),
            Self::Push => include_bytes!("../assets/icons/actions/push.svg"),
            Self::Rebase => include_bytes!("../assets/icons/history/rebase.svg"),
            Self::Repository => include_bytes!("../assets/icons/history/repository.svg"),
            Self::Search => include_bytes!("../assets/icons/actions/search.svg"),
            Self::Settings => include_bytes!("../assets/icons/controls/settings.svg"),
            Self::Star => include_bytes!("../assets/icons/controls/star.svg"),
            Self::Stash => include_bytes!("../assets/icons/history/stash.svg"),
            Self::Stop => include_bytes!("../assets/icons/actions/stop.svg"),
            Self::Tag => include_bytes!("../assets/icons/history/tag.svg"),
            Self::TextFile => include_bytes!("../assets/icons/files/text-file.svg"),
            Self::Toml => include_bytes!("../assets/icons/config/toml.svg"),
            Self::Warning => include_bytes!("../assets/icons/controls/warning.svg"),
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

#[path = "file_icons.rs"]
mod file_icons;
