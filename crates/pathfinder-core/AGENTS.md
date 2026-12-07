# pathfinder-core AGENTS.md

- `src/lib.rs` must remain exports-only (`mod` + curated `pub use`, `#![deny(clippy::print_stdout, clippy::print_stderr)]`).
- All public fallible APIs return `crate::Result<T>` backed by `crate::Error` (`thiserror`).
- `AppSettings` carries `schema_version`, uses `serde_ignored` to report unknown keys without crashing, derives `schemars::JsonSchema`, and must stay in sync with `docs/schemas/settings.schema.json` (`just write-config-schema`).
- Every i18n key referenced in `pathfinder-app/src` must exist in `locales/en.json` with exact `{placeholder}` parity across all 7 languages and zero third-party client names.
- Never invoke `cmd.exe /C start` with untrusted file paths or URLs.
