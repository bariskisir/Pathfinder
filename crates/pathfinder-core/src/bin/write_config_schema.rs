//! Writes the generated `AppSettings` JSON schema to a target file path.

use pathfinder_core::AppSettings;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let out_path = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("docs/schemas/settings.schema.json"));

    let schema = match AppSettings::json_schema_pretty() {
        Ok(s) => s,
        Err(_) => return ExitCode::FAILURE,
    };

    if let Some(parent) = out_path.parent()
        && !parent.as_os_str().is_empty()
        && fs::create_dir_all(parent).is_err()
    {
        return ExitCode::FAILURE;
    }

    if fs::write(&out_path, schema).is_err() {
        return ExitCode::FAILURE;
    }

    ExitCode::SUCCESS
}
