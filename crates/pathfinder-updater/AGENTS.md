# pathfinder-updater AGENTS.md

- `src/lib.rs` must remain exports-only with private modules, curated `pub use`, and `#![deny(clippy::print_stdout, clippy::print_stderr)]`.
- Expose `Error` (alias `UpdateError`) and `Result<T>` (alias `UpdateResult<T>`) preserving underlying `#[source]` chains.
- Enforce strict 256 MiB bounded reads on all downloads and archive extractions, reject `.`/`..` path traversal, verify `SHA256SUMS.txt` before installation, and write temporary installers only into private `tempfile` directories.
