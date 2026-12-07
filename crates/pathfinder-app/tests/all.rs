//! Aggregated headless GPUI integration test binary for `pathfinder-app`.
//!
//! Consolidates all UI integration suites into a single test binary to minimize
//! Windows link overhead.

#![cfg(feature = "test-support")]
// Integration test harnesses use `unwrap`/`expect` in setup helpers outside `#[test]` bodies.
#![allow(clippy::expect_used, clippy::unwrap_used)]

#[path = "ui_compare_blame/mod.rs"]
mod ui_compare_blame;
#[path = "ui_interaction/mod.rs"]
mod ui_interaction;
#[path = "ui_prefs_push/mod.rs"]
mod ui_prefs_push;
#[path = "ui_tests/mod.rs"]
mod ui_tests;
