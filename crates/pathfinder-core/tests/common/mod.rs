//! Shared workspace fixtures for `pathfinder-core` integration suites.

use std::path::PathBuf;

/// Absolute path to the workspace-wide translation catalogs.
pub fn workspace_locales_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("locales")
}

/// Absolute path to the checked-in settings schema.
pub fn workspace_schema_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("docs")
        .join("schemas")
        .join("settings.schema.json")
}
