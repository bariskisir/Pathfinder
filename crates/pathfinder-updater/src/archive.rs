use crate::{UpdateError, UpdateResult};
use flate2::read::GzDecoder;
use std::io::{Cursor, Read};
use tar::Archive;
use zip::ZipArchive;

/// Extracts `binary_name` from a `.zip` or `.tar.gz` release archive in memory.
pub fn extract_binary_from_archive(
    archive_bytes: &[u8],
    archive_name: &str,
    binary_name: &str,
) -> UpdateResult<Vec<u8>> {
    let lower = archive_name.to_ascii_lowercase();
    if lower.ends_with(".zip") {
        let cursor = Cursor::new(archive_bytes);
        let mut zip =
            ZipArchive::new(cursor).map_err(|e| UpdateError::ArchiveError(e.to_string()))?;
        for i in 0..zip.len() {
            let mut file = zip
                .by_index(i)
                .map_err(|e| UpdateError::ArchiveError(e.to_string()))?;
            let name = file
                .name()
                .map_err(|e| UpdateError::ArchiveError(e.to_string()))?
                .replace('\\', "/");
            let base = name.rsplit('/').next().unwrap_or(&name);
            if base.eq_ignore_ascii_case(binary_name) {
                let mut buf = Vec::with_capacity(file.size() as usize);
                file.read_to_end(&mut buf)?;
                return Ok(buf);
            }
        }
        Err(UpdateError::ArchiveError(format!(
            "binary `{binary_name}` not found in zip archive"
        )))
    } else if lower.ends_with(".tar.gz") || lower.ends_with(".tgz") {
        let gz = GzDecoder::new(Cursor::new(archive_bytes));
        let mut archive = Archive::new(gz);
        for entry_res in archive
            .entries()
            .map_err(|e| UpdateError::ArchiveError(e.to_string()))?
        {
            let mut entry = entry_res.map_err(|e| UpdateError::ArchiveError(e.to_string()))?;
            let path = entry
                .path()
                .map_err(|e| UpdateError::ArchiveError(e.to_string()))?;
            let base = path
                .file_name()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default();
            if entry.header().entry_type().is_file() && base == binary_name {
                let mut buf = Vec::new();
                entry.read_to_end(&mut buf)?;
                return Ok(buf);
            }
        }
        Err(UpdateError::ArchiveError(format!(
            "binary `{binary_name}` not found in tar.gz archive"
        )))
    } else {
        Err(UpdateError::ArchiveError(format!(
            "unsupported archive format: {archive_name}"
        )))
    }
}
