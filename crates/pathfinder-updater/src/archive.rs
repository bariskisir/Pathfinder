use crate::{UpdateError, UpdateResult};
use flate2::read::GzDecoder;
use std::io::{Cursor, Read};
use tar::Archive;
use zip::ZipArchive;

/// Upper bound (256 MiB) on extracted executable size to guard against zip/tar bombs.
const MAX_EXTRACTED_BINARY_BYTES: u64 = 256 * 1024 * 1024;

fn read_bounded<R: Read>(reader: R, capacity_hint: u64) -> UpdateResult<Vec<u8>> {
    let cap = capacity_hint.min(64 * 1024 * 1024) as usize;
    let mut buf = Vec::with_capacity(cap);
    reader
        .take(MAX_EXTRACTED_BINARY_BYTES + 1)
        .read_to_end(&mut buf)?;
    if buf.len() as u64 > MAX_EXTRACTED_BINARY_BYTES {
        return Err(UpdateError::ArchiveError(
            "extracted binary exceeds maximum allowed size".to_string(),
        ));
    }
    Ok(buf)
}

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
            let file = zip
                .by_index(i)
                .map_err(|e| UpdateError::ArchiveError(e.to_string()))?;
            let name = file
                .name()
                .map_err(|e| UpdateError::ArchiveError(e.to_string()))?
                .replace('\\', "/");
            let base = name.rsplit('/').next().unwrap_or(&name);
            if base.eq_ignore_ascii_case(binary_name) {
                let hint = file.size();
                return read_bounded(file, hint);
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
            let entry = entry_res.map_err(|e| UpdateError::ArchiveError(e.to_string()))?;
            let path = entry
                .path()
                .map_err(|e| UpdateError::ArchiveError(e.to_string()))?;
            let base = path
                .file_name()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default();
            if entry.header().entry_type().is_file() && base == binary_name {
                let hint = entry.size();
                return read_bounded(entry, hint);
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
