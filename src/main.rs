#![cfg_attr(all(target_os = "windows", not(test)), windows_subsystem = "windows")]
pub mod actions;
mod app;
pub mod assets;
pub mod foundation;
pub mod git;
pub mod review;
pub mod state;
mod telemetry;
#[cfg(test)]
#[path = "../tests/mod.rs"]
mod tests;
pub mod theme_bridge;
pub mod ui;
pub mod updates;

fn main() -> anyhow::Result<()> {
    let mut args = std::env::args_os().skip(1);
    let first = args.next();
    if first.as_deref() == Some(std::ffi::OsStr::new("--write-config-schema")) {
        let path = args.next().ok_or_else(|| anyhow::anyhow!("Expected a schema output path"))?;
        std::fs::write(path, foundation::AppSettings::json_schema_pretty()?)?;
    } else if first.as_ref().is_some_and(|arg| arg.to_string_lossy().starts_with("-")) || args.next().is_some() {
        anyhow::bail!("Expected a single repository path");
    } else {
        app::run(first.map(std::path::PathBuf::from));
    }
    Ok(())
}
