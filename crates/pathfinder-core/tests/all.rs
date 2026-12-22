//! Aggregated integration test binary for `pathfinder-core`.
//!
//! Suites are grouped by public feature area so a failure points at exactly one
//! subsystem while all scenarios still link into a single binary.

// Fixture helpers use `unwrap`/`expect` outside `#[test]` bodies.
#![allow(clippy::expect_used, clippy::unwrap_used)]

mod common;
mod external_tools;
mod i18n;
mod keymap;
mod platform;
mod secret_store;
mod settings;
mod syntax;
mod text;
mod theme;
