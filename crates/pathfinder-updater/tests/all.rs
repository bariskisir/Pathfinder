//! Aggregated integration test binary for `pathfinder-updater`.
//!
//! Suites are grouped by public feature area so a failure points at exactly one
//! subsystem while all scenarios still link into a single binary.

// Fixture helpers use `unwrap`/`expect` outside `#[test]` bodies.
#![allow(clippy::expect_used, clippy::unwrap_used)]

mod archive;
mod checksum;
mod common;
mod e2e;
mod github;
mod install;
mod platform;
